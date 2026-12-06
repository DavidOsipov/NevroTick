"""Synthetic, source-derived receiving controls; no Rust or native producer runs.

The serial pretty/nocapture literals follow Rust 1.100.0 commit
6b503e798d0cc01ca1052eeefaccee43893b0ff6: two outer failure headings and
the default panic hook's newline before its named thread. Process-prefix
cardinalities come from clock_journal_fixture/tests/process.rs. These are
receiver oracles, not recordings of actual failed Rust parents.
"""
from __future__ import annotations

from dataclasses import replace
import hashlib
import importlib.util
from importlib.machinery import ModuleSpec
import json
from pathlib import Path
from types import ModuleType
import unittest


SPEC: ModuleSpec | None = importlib.util.spec_from_file_location(
    "journal_parent_failure_metrics_control", Path(__file__).with_name("metrics.py"))
if SPEC is None or SPEC.loader is None:
    raise RuntimeError("The parent control cannot load its actual receiving owner.")
M: ModuleType = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(M)

PREFIX: str = "clock_journal_fixture::tests::process::"
HEALTHY: str = PREFIX + "healthy_process_reply_and_concurrent_writer_refusal"
ERROR: str = PREFIX + "ordinary_child_error_after_durable_marker_is_not_forced_termination"
CUT: str = PREFIX + "process_termination_at_reservation_effect_outcome_and_reply"
WORKER: str = PREFIX + "journal_child_worker"
PARENTS: tuple[str, ...] = (HEALTHY, ERROR, CUT)
NEIGHBOR: str = "healthy_owner"
LIBRARY_NAMES: tuple[str, ...] = tuple(sorted((*PARENTS, NEIGHBOR)))
PROCESS_SOURCE: str = "src/clock_journal_fixture/tests/process.rs"
SHARED_SOURCE: str = "src/clock_journal_fixture/tests.rs"
DIRECT_FOOTER: str = "error: test failed, to rerun pass `--lib`"
NATIVE_FOOTER: str = "error: test failed, to rerun pass `-p nevrotick-windows-service-fixture --lib`"
CASES: tuple[tuple[str, int], ...] = ((HEALTHY, 2), (ERROR, 1),
                                     (CUT, 1), (CUT, 2), (CUT, 3), (CUT, 4))


def successful_child() -> str:
    """One selected worker and four filtered tests, independent of the parser."""
    return (f"running 1 test\ntest {WORKER} ... ok\n\n"
            "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; "
            "4 filtered out; finished in 0.00s\n\n")


def deliberate_child_error() -> str:
    return (f"running 1 test\ntest {WORKER} ... Error: Deadline\nFAILED\n\n"
            f"failures:\n\nfailures:\n    {WORKER}\n\n"
            "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; "
            "4 filtered out; finished in 0.00s\n\n")


def parent_assertion(name: str, source: str, line: int) -> str:
    return (f"\nthread '{name}' (12345) panicked at {source}:{line}:5:\n"
            "assertion `left == right` failed\nFAILED\n")


def library_body(failed: str | None = None, *, cut_count: int = 4,
                 source: str = PROCESS_SOURCE, line: int | None = None,
                 one_heading: bool = False) -> str:
    """Five discovered tests: four ordinary identities and one ignored worker."""
    blocks: list[str] = ["\nrunning 5 tests\n"]
    for parent in PARENTS:
        blocks.append(f"test {parent} ... \n")
        if parent == HEALTHY:
            blocks.extend((successful_child(), successful_child()))
        elif parent == ERROR:
            blocks.append(deliberate_child_error())
        else:
            count: int = cut_count if failed == CUT else 4
            blocks.extend(f"running 1 test\ntest {WORKER} ... "
                          + ("ok\n" if failed != CUT and index == 3 else "\n")
                          for index in range(count))
        if failed == parent:
            location: int = line if line is not None else {HEALTHY: 514, ERROR: 549, CUT: 446}[parent]
            blocks.append(parent_assertion(parent, source, location))
        elif parent != CUT:
            blocks.append("ok\n")
        if parent == HEALTHY:
            blocks.append(f"test {WORKER} ... ignored, internal child worker; "
                          "parent supplies exact case and owned directory\n")
    if failed == NEIGHBOR:
        blocks.extend((f"test {NEIGHBOR} ... ",
                       parent_assertion(NEIGHBOR, "src/engine_worker_tests.rs", 9)))
    else:
        blocks.append(f"test {NEIGHBOR} ... ok\n")
    if failed is None:
        blocks.append("\ntest result: ok. 4 passed; 0 failed; 1 ignored; 0 measured; "
                      "0 filtered out; finished in 0.00s\n")
    else:
        headings: str = "\nfailures:\n" if one_heading else "\nfailures:\n\nfailures:\n"
        blocks.append(headings + f"    {failed}\n\n"
                      "test result: FAILED. 3 passed; 1 failed; 1 ignored; 0 measured; "
                      "0 filtered out; finished in 0.00s\n")
    return "".join(blocks)


def artifact_rows(root: str, *, fresh: bool = False) -> list[dict[str, object]]:
    roles: tuple[tuple[str, str, str, bool], ...] = (
        ("nevrotick_windows_service_fixture", "lib", "src/lib.rs", True),
        ("nevrotick_windows_service_fixture", "lib", "src/lib.rs", False),
        ("nevrotick-lab-s02-engine", "bin", "src/bin/engine.rs", False),
        ("nevrotick-lab-s02-broker", "bin", "src/bin/broker.rs", False),
        ("prestart-compiler-owner", "bin", "src/bin/prestart_compiler_owner.rs", False),
        ("nevrotick-lab-s02-engine", "bin", "src/bin/engine.rs", True),
        ("nevrotick-lab-s02-broker", "bin", "src/bin/broker.rs", True),
        ("prestart-compiler-owner", "bin", "src/bin/prestart_compiler_owner.rs", True),
        ("entrypoints", "test", "tests/entrypoints.rs", True),
    )
    result: list[dict[str, object]] = []
    for index, (name, kind, source, test) in enumerate(roles):
        tag: str = f"{index:016x}"
        executable: str | None = None if kind == "lib" else "/work/target/debug/" + name
        if test:
            executable = (f"/work/target/debug/build/nevrotick-windows-service-fixture/{tag}/out/"
                          + name.replace("-", "_") + "-" + tag)
        result.append({"reason": "compiler-artifact", "manifest_path": root + "/Cargo.toml",
                       "package_id": "path+file://" + root + "#nevrotick-windows-service-fixture@0.0.0",
                       "target": {"name": name, "kind": [kind], "src_path": root + "/" + source},
                       "profile": {"test": test}, "fresh": fresh, "executable": executable,
                       "filenames": [executable] if executable else []})
    return result


def build_output(root: str = "/work/source/tools/windows-service-fixture", *, fresh: bool = False) -> str:
    return "\n".join(json.dumps(row) for row in
                     [*artifact_rows(root, fresh=fresh), {"reason": "build-finished", "success": True}])


def launch(*, verbose: bool = False) -> str:
    path: str = ("/work/target/debug/build/nevrotick-windows-service-fixture/0000000000000000/out/"
                 "nevrotick_windows_service_fixture-0000000000000000")
    return f"     Running `{path}`\n" if verbose else f"     Running unittests src/lib.rs ({path})\n"


def fixture_output(body: str, *, footer: str = DIRECT_FOOTER, complete: bool = False) -> str:
    blocks: list[str] = [build_output(fresh=True), launch() + body]
    if complete:
        sources: tuple[str, ...] = ("unittests src/bin/engine.rs", "unittests src/bin/broker.rs",
                                    "unittests src/bin/prestart_compiler_owner.rs", "tests/entrypoints.rs")
        rows: list[dict[str, object]] = artifact_rows("/work/source/tools/windows-service-fixture")
        for source, row in zip(sources, (rows[5], rows[6], rows[7], rows[8]), strict=True):
            blocks.append(f"     Running {source} ({row['executable']})\n"
                          "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; "
                          "0 filtered out; finished in 0.00s\n")
    elif footer:
        blocks.append(footer)
    return "\n".join(blocks)


class JournalParentFailureControls(unittest.TestCase):
    """Reach actual receiving owners with independent bounded transcript facts."""

    def replay(self, body: str, *, footer: str = DIRECT_FOOTER,
               library_names: object = LIBRARY_NAMES, owner: object = None) -> dict[str, object]:
        build: dict[str, object] = {"exit_code": 0, "failure": None, "output": build_output()}
        test: dict[str, object] = {"exit_code": 101, "failure": None, "output": fixture_output(body, footer=footer)}
        return M.replay_outcome(build, test, list(LIBRARY_NAMES),
                                owner=M.JOURNAL_STORAGE_DIRECT if owner is None else owner,
                                journal_library_names=library_names)

    def test_healthy_complete_run_retains_seven_children_and_no_kill(self) -> None:
        observed: M.J.CompleteJournalRun = M.J.parse_journal_library(library_body())
        self.assertEqual(observed.ordinary_names, LIBRARY_NAMES)
        self.assertEqual(observed.ignored_workers, (WORKER,))
        self.assertEqual(observed.outer_summary_count, 4)
        self.assertEqual(len(observed.children), 7)
        outcome: dict[str, object] = M.replay_outcome(
            {"exit_code": 0, "failure": None, "output": build_output()},
            {"exit_code": 0, "failure": None, "output": fixture_output(library_body(), complete=True)},
            list(LIBRARY_NAMES), owner=M.JOURNAL_STORAGE_DIRECT, journal_library_names=LIBRARY_NAMES)
        self.assertEqual((outcome["kind"], outcome["kill_credit"]), ("survived", 0))

    def test_six_failed_prefixes_have_exact_parent_outcomes_and_disjoint_regions(self) -> None:
        for parent, count in CASES:
            body: str = library_body(parent, cut_count=count)
            with self.subTest(parent=parent, count=count):
                observed: M.J.FailedJournalRun = M.J.parse_failed_journal_library(body)
                self.assertEqual(observed.failed_names, (parent,))
                self.assertEqual(observed.ordinary_names, tuple(name for name in LIBRARY_NAMES if name != parent))
                self.assertEqual(observed.outer_summary_count, 3)
                self.assertEqual(tuple(item.parent_name for item in observed.parent_outcomes), PARENTS)
                self.assertEqual(tuple(child for item in observed.parent_outcomes for child in item.children),
                                 observed.children)
                failed: M.J.FailedJournalParent = next(item for item in observed.parent_outcomes if item.parent_name == parent)
                self.assertIs(type(failed), M.J.FailedJournalParent)
                self.assertEqual(len(failed.children), count)
                self.assertEqual(failed.assertion_source, PROCESS_SOURCE)
                self.assertEqual(failed.assertion_line, 514 if parent == HEALTHY else 549 if parent == ERROR else 446)
                self.assertTrue(all(type(item) is M.J.PassedJournalParent
                                    for item in observed.parent_outcomes if item.parent_name != parent))
                self.assertLess(failed.children[-1].end_line, failed.assertion_start_line)
                lines: list[str] = body.splitlines()
                self.assertTrue(lines[failed.assertion_start_line - 1].startswith(f"thread '{parent}'"))
                self.assertEqual(lines[failed.end_line - 1], "FAILED")
                self.assertEqual(len(observed.children), count + 3 if parent == CUT else 7)
                for previous, following in zip(observed.children, observed.children[1:]):
                    self.assertLess(previous.end_line, following.start_line)

    def test_shared_status_helper_is_credited_only_to_its_actual_parent(self) -> None:
        for parent in (ERROR, CUT):
            body: str = library_body(parent, cut_count=1, source=SHARED_SOURCE, line=62)
            with self.subTest(parent=parent):
                cause: dict[str, object] = self.replay(body)["cause"]
                self.assertEqual([(item["test"], item["source"], item["line"]) for item in cause["causes"]],
                                 [(parent, SHARED_SOURCE, 62)])

    def test_failed_parent_construction_rejects_inexact_types_and_overlapping_regions(self) -> None:
        observed: M.J.FailedJournalRun = M.J.parse_failed_journal_library(library_body(CUT, cut_count=2))
        failed: M.J.FailedJournalParent = observed.parent_outcomes[2]
        changes: tuple[dict[str, object], ...] = (
            {"parent_name": WORKER}, {"parent_name": "foreign_parent"}, {"children": list(failed.children)},
            {"children": ()}, {"children": (failed.children[0], failed.children[0])},
            {"start_line": True}, {"start_line": 0}, {"end_line": True}, {"end_line": failed.start_line - 1},
            {"assertion_start_line": True}, {"assertion_start_line": failed.children[-1].end_line},
            {"assertion_end_line": failed.assertion_start_line - 1}, {"assertion_end_line": failed.end_line + 1},
            {"assertion_source": True}, {"assertion_source": ""}, {"assertion_line": True}, {"assertion_line": 0},
        )
        for change in changes:
            with self.subTest(change=change), self.assertRaises(M.J.ReceiptError):
                replace(failed, **change)
        passed: M.J.PassedJournalParent = observed.parent_outcomes[0]
        for change in ({"parent_name": True}, {"parent_name": WORKER}, {"children": list(passed.children)},
                       {"children": ()}, {"start_line": True}, {"end_line": passed.children[-1].end_line}):
            with self.subTest(passed_change=change), self.assertRaises(M.J.ReceiptError):
                replace(passed, **change)

    def test_failed_run_construction_binds_tuple_order_counts_and_actual_failed_membership(self) -> None:
        observed: M.J.FailedJournalRun = M.J.parse_failed_journal_library(library_body(HEALTHY))
        changes: tuple[dict[str, object], ...] = (
            {"parent_outcomes": list(observed.parent_outcomes)}, {"parent_outcomes": ()},
            {"parent_outcomes": tuple(reversed(observed.parent_outcomes))},
            {"parent_outcomes": (observed.parent_outcomes[0],) * 3},
            {"parent_outcomes": (object(), observed.parent_outcomes[1], observed.parent_outcomes[2])},
            {"children": observed.children[:-1]}, {"failed_names": [HEALTHY]}, {"failed_names": ()},
            {"outer_summary_count": True}, {"outer_summary_count": 4},
            {"ordinary_names": tuple(sorted(PARENTS)), "failed_names": (NEIGHBOR,)},
        )
        for change in changes:
            with self.subTest(change=change), self.assertRaises(M.J.ReceiptError):
                replace(observed, **change)

    def test_parent_and_run_observations_are_immutable(self) -> None:
        observed: M.J.FailedJournalRun = M.J.parse_failed_journal_library(library_body(ERROR))
        for item, field in ((observed, "parent_outcomes"), (observed.parent_outcomes[1], "assertion_source"),
                            (observed.parent_outcomes[0], "parent_name")):
            with self.subTest(field=field), self.assertRaises(AttributeError):
                setattr(item, field, None)

    def test_wrong_child_prefix_counts_and_worker_identities_refuse(self) -> None:
        healthy: str = library_body(HEALTHY)
        error: str = library_body(ERROR)
        cut: str = library_body(CUT, cut_count=1)
        cases: tuple[str, ...] = (
            healthy.replace(successful_child(), "", 1),
            healthy.replace(successful_child(), successful_child() * 2, 1),
            error.replace(deliberate_child_error(), "", 1),
            error.replace(deliberate_child_error(), deliberate_child_error() * 2, 1),
            error.replace("Error: Deadline", "Error: Construction"),
            cut.replace(f"running 1 test\ntest {WORKER} ... \n", "", 1),
            library_body(CUT, cut_count=5),
            cut.replace("4 filtered out", "3 filtered out", 1),
            cut.replace(WORKER, WORKER + "_foreign", 1),
        )
        for index, body in enumerate(cases):
            with self.subTest(case=index), self.assertRaises(M.J.ReceiptError):
                M.J.parse_failed_journal_library(body)

    def test_outer_failure_listing_counts_and_two_headings_are_mandatory(self) -> None:
        body: str = library_body(CUT, cut_count=1)
        tail: str = f"\nfailures:\n\nfailures:\n    {CUT}\n"
        cases: tuple[str, ...] = (
            body.replace(tail, f"\nfailures:\n    {CUT}\n"),
            body.replace(tail, f"\nfailures:\n\nfailures:\n\nfailures:\n    {CUT}\n"),
            body.replace(tail, f"\nfailures:\n\nfailures:\n    {HEALTHY}\n"),
            body.replace(tail, f"\nfailures:\n\nfailures:\n    {CUT}\n    {CUT}\n"),
            body.replace("3 passed; 1 failed; 1 ignored", "4 passed; 1 failed; 1 ignored"),
            body.replace("3 passed; 1 failed; 1 ignored", "3 passed; 0 failed; 1 ignored"),
            body.replace("3 passed; 1 failed; 1 ignored", "3 passed; 1 failed; 2 ignored"),
            body.replace("running 5 tests", "running 6 tests"),
            body.rsplit("test result: FAILED.", 1)[0],
        )
        for index, damaged in enumerate(cases):
            with self.subTest(case=index), self.assertRaises(M.J.ReceiptError):
                M.J.parse_failed_journal_library(damaged)

    def test_nonsemantic_or_incomplete_parent_completion_never_receives_credit(self) -> None:
        body: str = library_body(CUT, cut_count=1)
        assertion: str = parent_assertion(CUT, PROCESS_SOURCE, 446)
        cases: tuple[str, ...] = (
            body.replace(assertion, "Error: Deadline\nFAILED\n"),
            body.replace(assertion, "Error: ChildExited(101)\nFAILED\n"),
            body.replace("assertion `left == right` failed", "arbitrary panic"),
            body.replace(assertion, assertion.replace("FAILED\n", "")),
            body.replace(assertion, assertion.replace("FAILED\n", "ok\n")),
            body.replace("\n\nthread '" + CUT, "thread '" + CUT),
            body.replace(assertion, assertion.replace("\nFAILED", "\ncleanup failed\nFAILED")),
            body.replace(assertion, assertion.replace("\nFAILED", "\nstack backtrace:\nFAILED")),
            body + "S3.3 fixture child termination fallback failed\n",
            body + "S3.3 fixture child exit observation fallback failed\n",
        )
        for index, damaged in enumerate(cases):
            with self.subTest(case=index), self.assertRaises(M.Incomplete):
                self.replay(damaged)

    def test_all_six_source_reachable_parent_prefixes_reach_actual_direct_replay(self) -> None:
        for parent, count in CASES:
            body: str = library_body(parent, cut_count=count)
            with self.subTest(parent=parent, count=count):
                outcome: dict[str, object] = self.replay(body)
                self.assertEqual((outcome["kind"], outcome["kill_credit"]), ("killed", 1))
                self.assertEqual([(item["test"], item["source"], item["line"])
                                  for item in outcome["cause"]["causes"]],
                                 [(parent, PROCESS_SOURCE, 514 if parent == HEALTHY else 549 if parent == ERROR else 446)])

    def test_parent_kill_requires_the_exact_bound_library_partition(self) -> None:
        body: str = library_body(CUT, cut_count=1)
        partitions: tuple[object, ...] = (None, True, list(LIBRARY_NAMES), (), LIBRARY_NAMES[:-1],
            (*LIBRARY_NAMES, "external_entrypoint"), tuple(reversed(LIBRARY_NAMES)),
            (*LIBRARY_NAMES, LIBRARY_NAMES[-1]), tuple(name for name in LIBRARY_NAMES if name != CUT))
        for names in partitions:
            with self.subTest(partition=names), self.assertRaises(M.Incomplete):
                self.replay(body, library_names=names)
        with self.assertRaises(M.Incomplete):
            M.classify_cause(launch() + body, list(LIBRARY_NAMES),
                             assertion_files=M.JOURNAL_STORAGE_ASSERTIONS, journal_library_names=LIBRARY_NAMES)

    def test_parent_threads_sources_and_selected_owners_cannot_be_borrowed(self) -> None:
        body: str = library_body(CUT, cut_count=1)
        cases: tuple[str, ...] = (
            body.replace(f"thread '{CUT}'", f"thread '{HEALTHY}'"),
            body.replace(f"thread '{CUT}'", f"thread '{WORKER}'"),
            body.replace(f"thread '{CUT}'", "thread 'foreign_thread'"),
            body.replace(PROCESS_SOURCE, "src/host_tests.rs"),
            body.replace(PROCESS_SOURCE, "../" + PROCESS_SOURCE),
            body.replace(PROCESS_SOURCE, "src/clock_journal_fixture/storage.rs"),
            body.replace(f"test {CUT} ... ", f"test {CUT}_foreign ... ", 1),
        )
        for index, damaged in enumerate(cases):
            with self.subTest(case=index), self.assertRaises(M.Incomplete):
                self.replay(damaged)
        for owner in (M.JOURNAL_CODEC_DIRECT, M.WRITER_DIRECT):
            with self.subTest(owner=owner), self.assertRaises(M.Incomplete):
                self.replay(body, owner=owner)

    def test_raw_digest_and_only_the_actual_failed_parent_survive_child_masking(self) -> None:
        body: str = library_body(CUT, cut_count=2)
        runtime: str = launch() + body + DIRECT_FOOTER + "\n"
        observed: dict[str, object] = M.classify_cause(runtime, list(LIBRARY_NAMES),
            assertion_files=M.JOURNAL_STORAGE_ASSERTIONS, journal_library_names=LIBRARY_NAMES,
            journal_footer_mode="direct")
        self.assertEqual(observed["log_sha256"], hashlib.sha256(runtime.encode()).hexdigest())
        self.assertEqual([item["test"] for item in observed["causes"]], [CUT])
        child_only: str = library_body()
        with self.assertRaises(M.Incomplete):
            self.replay(child_only)
        forged_child: str = body.replace(f"test {WORKER} ... Error: Deadline", (
            f"test {WORKER} ... \nthread '{CUT}' (12345) panicked at {SHARED_SOURCE}:62:5:\n"
            "assertion `left == right` failed"))
        with self.assertRaises(M.Incomplete):
            self.replay(forged_child)

    def test_pure_parser_rejects_cargo_footer_and_replay_requires_one_terminal_direct_footer(self) -> None:
        body: str = library_body(CUT, cut_count=1)
        self.assertEqual(self.replay(body)["kill_credit"], 1)
        with self.assertRaises(M.J.ReceiptError):
            M.J.parse_failed_journal_library(body + DIRECT_FOOTER + "\n")
        footers: tuple[str, ...] = ("", NATIVE_FOOTER, "error: test failed, to rerun pass `--test entrypoints`",
            DIRECT_FOOTER + "\n" + DIRECT_FOOTER, DIRECT_FOOTER + "\nforeign trailing bytes",
            DIRECT_FOOTER + "\r", DIRECT_FOOTER + "\r\r\n")
        for footer in footers:
            with self.subTest(footer=footer), self.assertRaises(M.Incomplete):
                self.replay(body, footer=footer)
        with self.assertRaises(M.Incomplete):
            self.replay(DIRECT_FOOTER + "\n" + body)
        ignored: str = f"test {WORKER} ... ignored, "
        for error_record in (DIRECT_FOOTER, NATIVE_FOOTER, "error: unrelated diagnostic record"):
            # This gap follows the completed healthy parent and precedes the
            # ignored worker. A terminal footer cannot hide an earlier error.
            damaged: str = body.replace(ignored, error_record + "\n" + ignored, 1)
            with self.subTest(mid_body_error=error_record), self.assertRaises(M.Incomplete):
                self.replay(damaged)

    def test_native_classifier_requires_its_selected_footer_mode(self) -> None:
        body: str = library_body(ERROR)
        runtime: str = launch(verbose=True) + body + NATIVE_FOOTER + "\n"
        observed: dict[str, object] = M.classify_cause(runtime, list(LIBRARY_NAMES),
            assertion_files=M.JOURNAL_STORAGE_ASSERTIONS, journal_library_names=LIBRARY_NAMES,
            journal_footer_mode="native")
        self.assertEqual([item["test"] for item in observed["causes"]], [ERROR])
        for mode, footer in (("native", DIRECT_FOOTER), ("direct", NATIVE_FOOTER), (None, NATIVE_FOOTER)):
            with self.subTest(mode=mode, footer=footer), self.assertRaises(M.Incomplete):
                M.classify_cause(launch(verbose=True) + body + footer + "\n", list(LIBRARY_NAMES),
                    assertion_files=M.JOURNAL_STORAGE_ASSERTIONS, journal_library_names=LIBRARY_NAMES,
                    journal_footer_mode=mode)

    def test_actual_replay_refuses_incomplete_process_and_foreign_artifact_context(self) -> None:
        body: str = library_body(CUT, cut_count=1)
        build: dict[str, object] = {"exit_code": 0, "failure": None, "output": build_output()}
        test: dict[str, object] = {"exit_code": 101, "failure": None, "output": fixture_output(body)}
        cases: tuple[dict[str, object], ...] = (
            {**test, "failure": "wall timeout"}, {**test, "exit_code": 0}, {**test, "exit_code": 137},
            {**test, "output": test["output"].replace("unittests src/lib.rs", "tests/entrypoints.rs")},
            {**test, "output": test["output"].replace("/work/target/debug/", "/foreign/target/debug/")},
            {**test, "output": test["output"].replace('"src_path": "/work/source/tools/windows-service-fixture/src/lib.rs"',
                '"src_path": "/work/source/tools/windows-service-fixture/src/foreign.rs"', 1)},
        )
        for index, damaged in enumerate(cases):
            with self.subTest(case=index), self.assertRaises(M.Incomplete):
                M.replay_outcome(build, damaged, list(LIBRARY_NAMES), owner=M.JOURNAL_STORAGE_DIRECT,
                                 journal_library_names=LIBRARY_NAMES)

    def test_existing_source_receipt_guard_still_requires_serial_captured_environment(self) -> None:
        argv: list[str] = ["/toolchain/bin/cargo", "test", "--manifest-path",
            "/work/source/tools/windows-service-fixture/Cargo.toml", "--frozen", "--offline", "--all-targets",
            "--", "--test-threads=1"]
        options: list[str] = ["/usr/bin/bwrap", "--ro-bind", "/private/source-run/source", "/work/source",
            "--chdir", "/work/source", "--clearenv", "--setenv", "RUST_TEST_THREADS", "1"]
        suffix: list[str] = ["--", "/usr/bin/prlimit", "--as=8589934592", "--cpu=180", "--nproc=128",
            "--nofile=256", "--fsize=268435456", "--", *argv]
        binding: dict[str, object] = {"tools": {"helpers": {name: {"path": "/usr/bin/" + name}
                                              for name in ("bwrap", "prlimit")}}}
        row: dict[str, object] = {"argv": argv, "namespace_argv": argv, "exit_code": 0, "failure": None,
                     "command": options + suffix, "output": launch() + library_body()}
        M.source_command_custody(row, argv, {"work": "/private/source-run"}, binding)
        variants: tuple[list[str], ...] = (
            [part for part in options if part != "--clearenv"],
            [*options[:-1], "2"], [*options, "--setenv", "RUST_TEST_NOCAPTURE", "1"],
            [*options, "--setenv", "RUST_TEST_THREADS", "1"],
        )
        for index, changed in enumerate(variants):
            with self.subTest(case=index), self.assertRaises(M.Incomplete):
                M.source_command_custody({**row, "command": changed + suffix}, argv,
                                         {"work": "/private/source-run"}, binding)

    def test_unrelated_nocapture_uses_two_headings_and_refuses_the_old_one_heading_fixture(self) -> None:
        body: str = library_body(NEIGHBOR)
        build: dict[str, object] = {"exit_code": 0, "failure": None, "output": build_output()}
        cause: dict[str, object] = M.classify_cause(launch() + body, list(LIBRARY_NAMES))
        self.assertEqual([item["test"] for item in cause["causes"]], [NEIGHBOR])
        test: dict[str, object] = {"exit_code": 101, "failure": None, "output": fixture_output(body)}
        outcome: dict[str, object] = M.replay_outcome(build, test, list(LIBRARY_NAMES))
        self.assertEqual((outcome["kind"], outcome["kill_credit"]), ("killed", 1))
        self.assertEqual([item["test"] for item in outcome["cause"]["causes"]], [NEIGHBOR])
        with self.assertRaises(M.J.ReceiptError):
            M.J.parse_failed_journal_library(library_body(NEIGHBOR, one_heading=True))
        with self.assertRaises(M.Incomplete):
            self.replay(library_body(NEIGHBOR, one_heading=True))

    def test_library_partition_projects_the_actual_admitted_launch_not_merged_names(self) -> None:
        argv: list[str] = ["/toolchain/bin/cargo", "test", "--manifest-path",
            "/work/source/tools/windows-service-fixture/Cargo.toml", "--frozen", "--offline", "--all-targets",
            "--", "--test-threads=1"]
        binding: dict[str, object] = {"candidate_sha256": "a" * 64, "tools": {"helpers": {
            name: {"path": "/usr/bin/" + name} for name in ("bwrap", "prlimit")}}}
        source: dict[str, object] = {"owner": "c" * 64}
        epoch: dict[str, object] = {"path": "/private/index", "sha256": "b" * 64}
        empty: str = ("test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; "
                      "0 filtered out; finished in 0.00s\n")
        later: str = ("test external_entrypoint ... ok\n"
                      "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; "
                      "0 filtered out; finished in 0.00s\n")
        parts: list[str] = fixture_output(library_body(), complete=True).rsplit(empty, 1)
        output: str = later.join(parts)
        command: list[str] = ["/usr/bin/bwrap", "--ro-bind", "/private/partition/source", "/work/source",
            "--chdir", "/work/source", "--clearenv", "--setenv", "RUST_TEST_THREADS", "1",
            "--", "/usr/bin/prlimit", "--as=8589934592", "--cpu=180", "--nproc=128", "--nofile=256",
            "--fsize=268435456", "--", *argv]
        row: dict[str, object] = {"argv": argv, "namespace_argv": argv, "command": command,
                     "exit_code": 0, "failure": None, "output": output}
        receipt: dict[str, object] = {**binding, "schema_version": 1, "scope": "source-only inert service fixture",
            "native_execution": False, "source_sha256": source, "work": "/private/partition",
            "lane": "fixture-test", "graph_binding": binding, "status": "passed",
            "received_graph_path": "/private/graph.json", "received_graph_sha256": "d" * 64,
            "bookends_passed": True, "index_bytes_unchanged": True, "index_before": epoch,
            "index_after": dict(epoch), "commands": [row]}
        args: tuple[dict[str, object], dict[str, object], str, str] = (binding, source, "/private/graph.json", "d" * 64)
        self.assertEqual(M.ordinary_fixture_tests(receipt, *args), sorted((*LIBRARY_NAMES, "external_entrypoint")))
        self.assertEqual(M.ordinary_fixture_library_tests(receipt, *args), LIBRARY_NAMES)
        for changed in ({**receipt, "bookends_passed": False},
                        {**receipt, "received_graph_sha256": "e" * 64},
                        {**receipt, "commands": [{**row, "command": ["foreign", *command[1:]]}]},
                        {**receipt, "commands": [{**row, "output": output.rsplit("test result:", 1)[0]}]}):
            with self.subTest(changed=changed), self.assertRaises(M.Incomplete):
                M.ordinary_fixture_library_tests(changed, *args)
        legacy: str = "test healthy_owner ... ok\n" + later.split("\n", 1)[1]
        old_receipt: dict[str, object] = {**receipt, "commands": [{**row, "output": output.replace(library_body(), legacy)}]}
        self.assertIsNone(M.ordinary_fixture_library_tests(old_receipt, *args))


if __name__ == "__main__":
    unittest.main()
