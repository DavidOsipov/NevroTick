"""Exercise workflow shells with private outputs and inert acquisition probes."""
from pathlib import Path
import json
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]


def workflow_step(file, title):
    """Select one named step without evaluating workflow expressions."""
    text = (ROOT / file).read_text()
    return text.split("      - name: " + title + "\n", 1)[1].split("\n      - name: ", 1)[0]


def acquisition_step(file, title):
    """Extract one literal run block; do not evaluate workflow expressions."""
    section = workflow_step(file, title)
    body = section.split("        run: |\n", 1)[1]
    lines = []
    for line in body.splitlines():
        if line and not line.startswith("          "):
            break
        lines.append(line[10:])
    return "\n".join(lines) + "\n"


PROBE = '''#!/usr/bin/python3
import json,os,pathlib,sys
name=pathlib.Path(sys.argv[0]).name
log=pathlib.Path(os.environ['PROBE_LOG'])
rows=[json.loads(x) for x in log.read_text().splitlines()] if log.exists() else []
row={'program':name,'args':sys.argv[1:]}
with log.open('a') as f:f.write(json.dumps(row)+'\\n')
if name=='timeout':
    args=sys.argv[1:]
    if '--maximum-bytes' not in args or '--sha256' not in args or '--allowed-origin' not in args:
        sys.exit(19)
    count=sum(x['program']=='timeout' for x in rows)
    mode=os.environ['PROBE_MODE']
    if mode=='refuse' or (mode=='recover' and count<2):sys.exit(17)
elif name=='sha256sum':
    sys.stdin.read()
elif name=='python3':
    sys.exit('Unexpected direct Python route; downloads need the outer deadline.')
sys.exit(0)
'''


class WorkflowAcquisitionControls(unittest.TestCase):
    def test_rust_ci_reports_qualification_scope_before_any_checkout(self) -> None:
        """Bind the notice to the unconditional job and inspect its real Bash output."""
        file = ".github/workflows/rust.yml"
        title = "Show incomplete qualification gates for this workflow"
        workflow = (ROOT / file).read_text()
        portable = workflow.split("\n  portable:\n", 1)[1].split("\n  service_fixture:\n", 1)[0]
        header, steps = portable.split("    steps:\n", 1)
        self.assertNotIn("    if:", header)
        self.assertNotIn("    needs:", header)
        self.assertTrue(steps.startswith(f"      - name: {title}\n        run: |\n"))
        self.assertNotIn("        if:", workflow_step(file, title))
        self.assertIn("    shell: bash --noprofile --norc -euo pipefail {0}\n", workflow)
        body = acquisition_step(file, title)
        self.assertNotIn("${{", body)
        command = ["/bin/bash", "--noprofile", "--norc", "-euo", "pipefail", "-c", body]
        with tempfile.TemporaryDirectory(prefix="qualification-summary-") as name:
            summary = Path(name) / "job summary.md"
            sha = "0123456789abcdef" * 2 + "01234567"
            env = {"GITHUB_SHA": sha, "GITHUB_RUN_ID": "9781", "GITHUB_RUN_ATTEMPT": "2",
                   "GITHUB_STEP_SUMMARY": str(summary)}
            run = subprocess.run(command, cwd=name, env=env, capture_output=True, timeout=5)
            self.assertEqual(run.returncode, 0, run.stderr)
            self.assertEqual(summary.read_text().splitlines(), [
                "## Release qualification is incomplete in this workflow",
                "",
                f"Run 9781, attempt 2. Workflow SHA {sha} (test merge on pull requests).",
                "",
                "CI success covers only the checks that ran. Review separate evidence for this exact candidate.",
                "",
                "| Gate | Evidence in this workflow | Requirement |",
                "| --- | --- | --- |",
                "| Mutation | Incomplete | At least 95% per critical source file |",
                "| Coverage | Incomplete | At least 90% of executable lines per security-primitive module |",
                "| Native Windows | Incomplete | Verify behavior on Windows 11 26H2 x64 and Server 2025 x64 Desktop Experience |",
            ])
            for key, invalid in (("GITHUB_SHA", sha[:-1]), ("GITHUB_SHA", sha + "0"),
                                 ("GITHUB_SHA", sha[1:] + "!"), ("GITHUB_RUN_ID", "9\n# passed"),
                                 ("GITHUB_RUN_ATTEMPT", "2x"), ("GITHUB_STEP_SUMMARY", name)):
                with self.subTest(key=key, invalid=invalid):
                    summary.write_text("prior output\n")
                    refused = subprocess.run(command, cwd=name, env={**env, key: invalid},
                                             capture_output=True, timeout=5)
                    self.assertNotEqual(refused.returncode, 0)
                    self.assertEqual(summary.read_text(), "prior output\n")
                    self.assertEqual(refused.stdout, b"")
                    if key != "GITHUB_STEP_SUMMARY":
                        self.assertEqual(refused.stderr, b"Invalid workflow identity.\n")

    def test_portable_gate_runs_semantic_attribution_controls(self) -> None:
        title = "Check Engine semantic substitution sites and attribution"
        file = ".github/workflows/rust.yml"
        self.assertNotIn("        if:", workflow_step(file, title))
        self.assertEqual(acquisition_step(file, title).strip(),
                         "python3 -X dev -Werror -B -m unittest -v scripts.tests.test_engine_semantic_controls")

    def run_product_step(self, title: str, exit_code: int = 0, *, refuse_call: int = 1
                         ) -> tuple[subprocess.CompletedProcess[bytes], list[dict], dict[str, str], dict[str, str]]:
        """Exercise the actual shell with a recorder instead of the Rust runner."""
        file: str = ".github/workflows/rust.yml"
        section: str = workflow_step(file, title)
        raw_environment: dict[str, str] = dict(line.strip().split(": ", 1) for line in
                               section.split("        env:\n", 1)[1].split("        run:", 1)[0].splitlines())
        with tempfile.TemporaryDirectory(prefix="product-profile-shell-") as name:
            base: Path = Path(name)
            probe: Path = base / "python3"
            probe.write_text(
                "#!/usr/bin/python3\nimport json,os,sys\nfrom pathlib import Path\n"
                "log: Path = Path(os.environ['PROBE_LOG'])\n"
                "call_number: int = len(log.read_text().splitlines()) + 1 if log.exists() else 1\n"
                "with open(os.environ['PROBE_LOG'],'a') as output:\n"
                " json.dump({'args':sys.argv[1:],'rustup':os.environ.get('RUSTUP_TOOLCHAIN'),"
                "'flags':os.environ.get('RUSTFLAGS'),'nextest_binary':os.environ.get('NEXTEST_BINARY'),"
                "'nextest_retries':os.environ.get('NEXTEST_RETRIES')},output);output.write('\\n')\n"
                "sys.exit(int(os.environ['PROBE_EXIT']) if call_number == int(os.environ['PROBE_REFUSE_CALL']) else 0)\n"
            )
            probe.chmod(0o700)
            environment: dict[str, str] = {"PATH": str(base) + ":/usr/bin:/bin", "RUSTUP_HOME": str(base / "rustup"),
                           "RUNNER_TEMP": str(base),
                           "RUSTUP_TOOLCHAIN": "ambient-manager-selection", "RUSTFLAGS": "must-remain-visible",
                           "NEXTEST_RETRIES": "must-remain-visible",
                           "PROBE_LOG": str(base / "calls.jsonl"), "PROBE_EXIT": str(exit_code),
                           "PROBE_REFUSE_CALL": str(refuse_call)}
            environment.update({key: value.replace("${{ runner.temp }}", str(base))
                                for key, value in raw_environment.items()})
            run: subprocess.CompletedProcess[bytes] = subprocess.run(["/bin/bash", "--noprofile", "--norc", "-euo", "pipefail", "-c",
                                  acquisition_step(file, title)], cwd=base, env=environment,
                                 stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=10)
            calls: list[dict] = [json.loads(line) for line in (base / "calls.jsonl").read_text().splitlines()]
            return run, calls, environment, raw_environment

    def test_product_rows_route_default_and_ke_profiles_to_exact_fresh_inputs(self):
        rows = (
            ("Check the frozen dependency graph before package code executes", "dependencies", None,
             "ui-m0-dependencies.json"),
            ("Verify actual portable product code in the isolated row", "portable", None,
             "ui-m0-portable.json"),
            ("Check the explicit KE dependency graph before its package code executes", "dependencies",
             "engine-ke-association", "engine-ke-association-dependencies.json"),
            ("Verify actual portable KE ownership in the isolated explicit profile", "portable",
             "engine-ke-association", "engine-ke-association-portable.json"),
        )
        for title, lane, profile, receipt in rows:
            with self.subTest(step=title):
                run, calls, environment, raw_environment = self.run_product_step(title)
                self.assertEqual(run.returncode, 0, run.stderr.decode())
                expected_environment = {"PRODUCT_SCRATCH": "${{ runner.temp }}",
                                        "VENDOR_DIR": "${{ runner.temp }}/ui-m0-vendor"}
                expected = ["-B", "scripts/verify.py", "--lane", lane]
                if profile is not None:
                    expected += ["--profile", profile]
                expected += ["--toolchain-dir", environment["RUSTUP_HOME"] +
                             "/toolchains/1.100.0-x86_64-unknown-linux-gnu",
                             "--vendor-dir", environment["VENDOR_DIR"],
                             "--scratch-root", environment["PRODUCT_SCRATCH"]]
                if lane == "dependencies":
                    expected_environment.update(METADATA_RECEIPT="${{ runner.temp }}/ui-m0-metadata.json",
                                                DENY_BINARY="${{ runner.temp }}/deny-tool/cargo-deny",
                                                DEPENDENCY_RECEIPT="${{ runner.temp }}/" + receipt)
                    expected += ["--deny", environment["DENY_BINARY"], "--advisory-receipt",
                                 environment["METADATA_RECEIPT"], "--json", environment["DEPENDENCY_RECEIPT"]]
                else:
                    expected_environment.update(NEXTEST_BINARY="${{ runner.temp }}/nextest-tool/cargo-nextest",
                                                PRODUCT_RECEIPT="${{ runner.temp }}/" + receipt)
                    expected += ["--nextest", environment["NEXTEST_BINARY"], "--json", environment["PRODUCT_RECEIPT"]]
                self.assertEqual(raw_environment, expected_environment)
                expected_calls: list[dict] = [{"args": expected, "rustup": None, "flags": "must-remain-visible",
                                               "nextest_binary": None, "nextest_retries": "must-remain-visible"}]
                if title == "Check the frozen dependency graph before package code executes":
                    expected_profile: str
                    for expected_profile in ("engine-roughtime-verification", "engine-ke-roughtime-verification"):
                        profile_arguments: list[str] = expected[:4] + ["--profile", expected_profile] + expected[4:-1]
                        profile_arguments.append(environment["RUNNER_TEMP"] + "/" + expected_profile + "-dependencies.json")
                        expected_calls.append(dict(expected_calls[0], args=profile_arguments))
                self.assertEqual(calls, expected_calls)

    def test_each_default_and_roughtime_graph_refusal_stops_later_dispatch(self) -> None:
        title: str = "Check the frozen dependency graph before package code executes"
        failed_call: int
        for failed_call in (1, 2, 3):
            with self.subTest(failed_call=failed_call):
                run: subprocess.CompletedProcess[bytes]
                calls: list[dict]
                run, calls, _, _ = self.run_product_step(title, exit_code=29, refuse_call=failed_call)
                self.assertEqual(run.returncode, 29, run.stderr.decode())
                self.assertEqual(len(calls), failed_call)

    def test_ke_rows_propagate_refusal_and_remain_required_after_acquisition(self):
        dependency = "Check the explicit KE dependency graph before its package code executes"
        portable = "Verify actual portable KE ownership in the isolated explicit profile"
        workflow = (ROOT / ".github/workflows/rust.yml").read_text()
        self.assertLess(workflow.index("Acquire the reviewed vendor bytes without executing package code"),
                        workflow.index(dependency))
        self.assertLess(workflow.index("Acquire current advisory and registry metadata separately"),
                        workflow.index(dependency))
        self.assertLess(workflow.index(dependency), workflow.index(portable))
        self.assertNotIn("continue-on-error:", workflow)
        for title in (dependency, portable):
            with self.subTest(step=title):
                self.assertNotIn("        if:", workflow_step(".github/workflows/rust.yml", title))
                run, calls, _, _ = self.run_product_step(title, exit_code=29)
                self.assertEqual(run.returncode, 29, run.stderr.decode())
                self.assertEqual(len(calls), 1)

    def test_strict_fixtures_use_pinned_runner_paths_and_propagate_failure(self):
        title = "Exercise strict compiler and runner rejection controls"
        workflow = (ROOT / ".github/workflows/rust.yml").read_text()
        self.assertLess(workflow.index("Acquire pinned test and dependency tools"), workflow.index(title))
        self.assertLess(workflow.index(title), workflow.index("Acquire current advisory"))
        with tempfile.TemporaryDirectory(prefix="strict-fixtures-shell-") as name:
            base = Path(name)
            stub = base / "env"
            stub.write_text("#!/usr/bin/python3\nimport json, os, sys\n"
                            "print(json.dumps(sys.argv[1:]))\n"
                            "sys.exit(int(os.environ['CONTROL_STATUS']))\n")
            stub.chmod(0o700)
            argv = ["/bin/bash", "--noprofile", "--norc", "-euo", "pipefail", "-c",
                    acquisition_step(".github/workflows/rust.yml", title)]
            for status in (0, 29):
                with self.subTest(status=status):
                    run = subprocess.run(
                        argv, cwd=base, env={"PATH": str(base) + ":/usr/bin:/bin",
                                             "RUNNER_TEMP": str(base), "RUSTUP_HOME": str(base / "rustup"),
                                             "CONTROL_STATUS": str(status), "RUSTUP_TOOLCHAIN": "1.100.0"},
                        capture_output=True, timeout=10,
                    )
                    self.assertEqual(run.returncode, status, run.stderr.decode())
                    self.assertEqual(json.loads(run.stdout), [
                        "-u", "RUSTUP_TOOLCHAIN", "PATH=/usr/bin:/bin", "python3",
                        "-X", "dev", "-Werror", "-B", "scripts/check-strict.py", "--fixtures",
                        "--fixture-toolchain-dir", str(base / "rustup/toolchains/1.100.0-x86_64-unknown-linux-gnu"),
                        "--fixture-nextest", str(base / "nextest-tool/cargo-nextest"),
                        "--json", str(base / "strict-fixtures.json"),
                    ])

    def test_profile_admission_controls_run_without_expanding_hosted_authority(self) -> None:
        with tempfile.TemporaryDirectory(prefix="profile-admission-shell-") as name:
            base = Path(name)
            probe = base / "python3"
            probe.write_text("#!/usr/bin/python3\nimport json,os,sys\n"
                             "with open(os.environ['PROBE_LOG'],'a') as output:\n"
                             " json.dump(sys.argv[1:],output);output.write('\\n')\n"
                             "if '--preview-contract' in sys.argv and 'REJECT_PREVIEW' in os.environ:\n"
                             " sys.exit(29)\n")
            probe.chmod(0o700)
            argv = ["/bin/bash", "--noprofile", "--norc", "-euo", "pipefail", "-c",
                    acquisition_step(".github/workflows/rust.yml", "Challenge product admission and result accounting")]
            environment = {"PATH": str(base) + ":/usr/bin:/bin",
                           "PROBE_LOG": str(base / "calls.jsonl")}
            run = subprocess.run(argv, cwd=base, env=environment,
                                 stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=10)
            self.assertEqual(run.returncode, 0, run.stderr.decode())
            calls = [json.loads(line) for line in (base / "calls.jsonl").read_text().splitlines()]
            strict = ["-X", "dev", "-Werror", "-B", "-m", "unittest", "-v",
                      "scripts.tests.test_strict_policy", "scripts.tests.test_strict_analysis_config",
                      "scripts.tests.test_preview_contract"]
            ke = ["-X", "dev", "-Werror", "-B", "-m", "unittest", "discover",
                  "-s", "scripts/tests", "-p", "test_engine_ke_dependency_profile.py", "-v"]
            self.assertEqual(calls.count(strict), 1)
            self.assertEqual(calls.count(ke), 1)
            preview = ["-X", "dev", "-Werror", "-B", "scripts/check-strict.py", "--preview-contract"]
            self.assertEqual(calls.count(preview), 1)
            (base / "calls.jsonl").unlink()
            refused = subprocess.run(argv, cwd=base, env={**environment, "REJECT_PREVIEW": "1"},
                                     stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=10)
            self.assertEqual(refused.returncode, 29, refused.stderr.decode())
            failed_calls = [json.loads(line) for line in (base / "calls.jsonl").read_text().splitlines()]
            self.assertEqual(failed_calls, calls[:calls.index(preview) + 1])
        workflow: str = (ROOT / ".github/workflows/rust.yml").read_text()
        self.assertIn("    name: UI-M0 portable model\n    runs-on: ubuntu-24.04\n    timeout-minutes: 45\n"
                      "    permissions:\n      contents: read\n", workflow)
        self.assertNotIn("--all-features", workflow)
        self.assertNotIn("--lane windows", workflow)

    def test_facade_step_removes_only_rustup_selection_before_pinned_direct_execution(self):
        with tempfile.TemporaryDirectory(prefix="facade-ci-environment-") as name:
            root = Path(name)
            probe = root / "python3"
            probe.write_text(
                "#!/usr/bin/python3\nimport os,sys\n"
                "assert 'RUSTUP_TOOLCHAIN' not in os.environ, 'manager selection reached direct runner'\n"
                "assert os.environ['RUSTFLAGS']=='rejection-control-remains-visible'\n"
                "assert '--toolchain-dir' in sys.argv\n"
                "assert sys.argv[sys.argv.index('--toolchain-dir')+1]=='/pinned-rustup/toolchains/1.100.0-x86_64-unknown-linux-gnu'\n"
            )
            probe.chmod(0o700)
            environment = {"PATH": str(root) + ":/usr/bin:/bin", "RUSTUP_TOOLCHAIN": "1.99.1",
                           "RUSTUP_HOME": "/pinned-rustup", "RUSTFLAGS": "rejection-control-remains-visible",
                           "ACCESSKIT_CONTROLS": str(root / "result")}
            run = subprocess.run(["/bin/bash", "--noprofile", "--norc", "-euo", "pipefail", "-c",
                                  acquisition_step(".github/workflows/rust.yml",
                                      "Exercise the actual AccessKit subclass through the portable facade")],
                                 cwd=root, env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=10)
            self.assertEqual(run.returncode, 0, run.stderr.decode())

    def run_step(self, file, title, mode):
        with tempfile.TemporaryDirectory(prefix="bounded-acquisition-shell-") as name:
            base = Path(name)
            binaries = base / "bin"
            binaries.mkdir()
            for program in ("timeout", "curl", "python3", "sha256sum", "tar", "mkdir", "sleep"):
                path = binaries / program
                path.write_text(PROBE)
                path.chmod(0o700)
            environment = {"PATH": str(binaries), "GITHUB_WORKSPACE": str(ROOT),
                           "PROBE_LOG": str(base / "calls.jsonl"), "PROBE_MODE": mode,
                           "LANG": "C.UTF-8"}
            run = subprocess.run(["/bin/bash", "--noprofile", "--norc", "-euo", "pipefail", "-c",
                                  acquisition_step(file, title)], cwd=base, env=environment,
                                 stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=10)
            calls = [json.loads(x) for x in (base / "calls.jsonl").read_text().splitlines()]
            return run, calls

    def test_refused_download_stops_before_verification_or_extraction(self):
        for file, title in (
            (".github/workflows/rust.yml", "Acquire pinned test and dependency tools and verify before execution"),
            (".github/workflows/security.yml", "Acquire and verify the fixed CodeQL bundle before execution"),
            (".github/workflows/security.yml", "Acquire and verify Gitleaks before execution"),
            (".github/workflows/rust-correctness.yml", "Verify and extract the pinned Rust-only CodeQL bundle"),
        ):
            with self.subTest(step=title):
                run, calls = self.run_step(file, title, "refuse")
                self.assertNotEqual(run.returncode, 0, run.stderr.decode())
                self.assertEqual(sum(x["program"] == "timeout" for x in calls), 3)
                self.assertFalse(any(x["program"] in ("curl", "tar", "sha256sum") for x in calls))

    def test_healthy_real_steps_pass_exact_pins_budgets_and_origins(self):
        expected = (
            (".github/workflows/rust.yml", "Acquire pinned test and dependency tools and verify before execution",
             ("33554432", "33554432")),
            (".github/workflows/security.yml", "Acquire and verify the fixed CodeQL bundle before execution",
             ("1073741824",)),
            (".github/workflows/security.yml", "Acquire and verify Gitleaks before execution", ("33554432",)),
            (".github/workflows/rust-correctness.yml", "Verify and extract the pinned Rust-only CodeQL bundle",
             ("134217728",)),
        )
        for file, title, budgets in expected:
            with self.subTest(step=title):
                run, calls = self.run_step(file, title, "healthy")
                self.assertEqual(run.returncode, 0, run.stderr.decode())
                downloads = [x["args"] for x in calls if x["program"] == "timeout"]
                self.assertEqual(tuple(x[x.index("--maximum-bytes") + 1] for x in downloads), budgets)
                self.assertFalse(any(x["program"] == "curl" for x in calls))
                for args in downloads:
                    self.assertIn("--kill-after=5s", args)
                    self.assertIn(str(ROOT / "scripts/bounded_download.py"), args)
                    self.assertIn("https://github.com", args)
                    self.assertIn("https://release-assets.githubusercontent.com", args)
                    self.assertRegex(args[args.index("--sha256") + 1], r"^[0-9a-f]{64}$")

    def test_transient_failure_has_finite_retry_and_useful_success(self):
        run, calls = self.run_step(".github/workflows/security.yml",
                                   "Acquire and verify Gitleaks before execution", "recover")
        self.assertEqual(run.returncode, 0, run.stderr.decode())
        self.assertEqual(sum(x["program"] == "timeout" for x in calls), 3)
        self.assertEqual(sum(x["program"] == "tar" for x in calls), 1)


if __name__ == "__main__":
    unittest.main()
