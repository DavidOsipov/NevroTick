# SPDX-License-Identifier: GPL-2.0-only
"""Exercise the real publication boundary in an owned temporary directory."""

from collections.abc import Callable, Iterator
from contextlib import contextmanager, redirect_stderr, redirect_stdout
from copy import deepcopy
import errno
from hashlib import sha256
import io
import json
import os
from pathlib import Path
import stat
import struct
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
from uuid import UUID

import prepare_payload as producer
import check_package as package_reader
from metadata.tests.test_pipeline import SourceFixture

sys.path.insert(0, str(producer.ROOT / "scripts/tests"))
from test_windows_pe import (_image, _LOAD, _OBSERVE_GUID, _OPTIONAL, _pdb,
                             _UI_GUID, with_import_modules)


def write_inert_static_build(build: Path) -> tuple[bytes, dict[str, object]]:
    """Make a self-contained static reader fixture, never a compiler receipt."""
    from test_build_inert import build_inert

    build.mkdir(mode=0o700)
    image_path = build / "Inert.exe"
    symbols_path = build / "Inert.pdb"
    image = with_import_modules(_image(3, pdb_path="Inert.pdb"), direct=("kernel32.dll",))
    struct.pack_into("<I", image, _OPTIONAL + 16, 0x1010)
    struct.pack_into("<H", image, _LOAD + 78, 0x800)
    image_path.write_bytes(image)
    symbols_path.write_bytes(_pdb())
    pair, pdb_pair, pdb = producer.read_export_pair(
        image_path, symbols_path, subsystem="console", load_profile="system32-only")
    sources = {name: sha256((producer.HERE / name).read_bytes()).hexdigest()
               for name in producer.INERT_SOURCES}
    reader_pin = sha256((producer.ROOT / "scripts/windows_pe.py").read_bytes()).hexdigest()
    recipe_pin = sha256((producer.HERE / "build_inert.py").read_bytes()).hexdigest()
    inputs = {str(producer.HERE / name): pin for name, pin in sources.items()}
    inputs[str(producer.HERE / "build_inert.py")] = recipe_pin
    inputs[str(producer.ROOT / "scripts/windows_pe.py")] = reader_pin
    splat: Path = Path("/mnt/c/Users/perso/AppData/Local/NevroTick/xwin-cache/splat")
    inputs.update({str(path): pin for path, pin in build_inert.TOOL_PINS.items()})
    inputs.update({str(splat / name): pin for name, pin in build_inert.LIBRARY_PINS.items()})
    inputs[str(build_inert.CRT_TYPE_SERVER_PDB)] = build_inert.CRT_TYPE_SERVER_PDB_PIN
    inputs["/fixture/python3.12"] = "b" * 64
    empty = sha256(b"").hexdigest()
    artifacts: dict[str, dict[str, str | int]] = {
        name: {"sha256": empty, "bytes": 0} for name in producer.INERT_ARTIFACTS}
    artifacts["Inert.exe"] = {"sha256": pair[1], "bytes": len(pair[0])}
    artifacts["Inert.pdb"] = {"sha256": pdb_pair[1], "bytes": len(pdb_pair[0])}
    commands: list[dict[str, object]] = [
        {"stage": stage, "argv": list(argv), "exit_code": 0, "log_sha256": empty, "log_bytes": 0}
        for stage, argv in build_inert.command_plan(splat)
    ]
    script_argv: list[str] = ["tools/windows-service-fixture/msix/build_inert.py", "--output",
                              "/fixture/original-output"]
    preentry = producer.service_preentry_declarations(pair[0])
    entry_va = preentry["image_base"] + preentry["entry_rva"]
    receipt: dict[str, object] = {
        "schema_version": 1, "scope": producer.INERT_RECEIPT_SCOPE,
        "status": "feasibility-static-only", "native_execution": False,
        "warning_limit": producer.INERT_WARNING_LIMIT,
        "interpreter": {"executable": "/fixture/python3", "resolved_executable": "/fixture/python3.12",
                        "executable_sha256": "b" * 64, "process_argv": ["python3", "-I", "-B", *script_argv],
                        "script_argv": script_argv, "isolated": 1, "optimize": 0,
                        "dont_write_bytecode": 1},
        "source_sha256": sources, "input_sha256": inputs,
        "pe_reader_sha256": reader_pin, "copied_pe_reader_sha256": reader_pin,
        "commands": commands, "artifacts": artifacts,
        "observations": {
            "pe": producer.pe_image_declarations(pair[0], image_path, subsystem="console",
                                                       imports=True, load_profile="system32-only"),
            "pdb": pdb, "preentry": preentry,
            "isa": {"baseline_object_has_entry": True, "baseline_has_no_avx2_marker": True,
                    "v3_object_has_expected_avx2_markers": True,
                    "linked_image_has_v3_markers": True,
                    "entry_va": entry_va, "v3_va": entry_va + 0x100},
            "pair_sha256": {"image": pair[1], "pdb": pdb_pair[1]},
        }, "limits": {"command_wall_seconds": build_inert.TIMEOUT, "core_bytes": 0,
                      "disk_floor_bytes": build_inert.MIN_FREE, "log_bytes": build_inert.MAX_OUTPUT,
                      "memory_floor_bytes": build_inert.MIN_MEMORY},
    }
    (build / "receipt.json").write_bytes(json.dumps(receipt, sort_keys=True).encode())
    return pair[0], receipt


class InertSourceStagingTests(unittest.TestCase):
    """Exercise the current ScmFixture image pin and its manifest consumer."""

    def test_wrong_inert_pin_refuses_before_publication_and_healthy_neighbor_stages(self) -> None:
        base = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="nevrotick-inert-stage-")))
        inputs = base / "inert-build"
        payload, _ = write_inert_static_build(inputs)
        image = inputs / "Inert.exe"
        receipt_pin = sha256((inputs / "receipt.json").read_bytes()).hexdigest()
        output = base / "payload"
        argv = [str(producer.HERE / "prepare_payload.py"),
                "--receipt", str(inputs / "roles.json"), "--receipt-sha256", "0" * 64,
                "--inert", str(image), "--inert-sha256", "0" * 64,
                "--inert-receipt-sha256", receipt_pin,
                "--output", str(output)]
        stdout = io.StringIO()
        stderr = io.StringIO()
        with (patch.object(sys, "argv", argv),
              patch.object(producer, "role_images", return_value={
                  stem + ".exe": stem.encode("ascii") for stem in producer.BINS}),
              redirect_stdout(stdout), redirect_stderr(stderr)):
            with self.assertRaises(SystemExit) as refused:
                producer.main()
        self.assertEqual(refused.exception.code, 1)
        self.assertIn("Inert PE/PDB differs from the selected build receipt", stderr.getvalue())
        self.assertFalse(output.exists())

        argv[argv.index("--inert-sha256") + 1] = sha256(payload).hexdigest()
        stdout = io.StringIO()
        with (patch.object(sys, "argv", argv),
              patch.object(producer, "role_images", return_value={
                  stem + ".exe": stem.encode("ascii") for stem in producer.BINS}),
              redirect_stdout(stdout)):
            producer.main()
        self.assertEqual((output / "Inert.exe").read_bytes(), payload)
        self.assertEqual(json.loads(stdout.getvalue())["Inert.exe"], sha256(payload).hexdigest())
        package_reader.check_manifest((output / "AppxManifest.xml").read_bytes())

    def test_recomputed_arbitrary_image_hash_cannot_replace_receipted_image(self) -> None:
        base = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="nevrotick-inert-cross-")))
        original, _ = write_inert_static_build(base / "build")
        altered = bytearray(original)
        altered[0x590] ^= 1
        image_path = base / "build/Inert.exe"
        image_path.write_bytes(altered)
        with self.assertRaisesRegex(ValueError, "Inert PE/PDB differs from the selected build receipt"):
            producer.inert_image(image_path, sha256((base / "build/receipt.json").read_bytes()).hexdigest(),
                                 sha256(altered).hexdigest())

    def test_repinned_receipt_with_false_source_claim_refuses_then_restored_receipt_admits(self) -> None:
        base = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="nevrotick-inert-source-")))
        image, receipt = write_inert_static_build(base / "build")
        image_path = base / "build/Inert.exe"
        receipt_path = base / "build/receipt.json"
        healthy_bytes = receipt_path.read_bytes()
        source_pins = receipt["source_sha256"]
        self.assertIsInstance(source_pins, dict)
        source_pins["inert.c"] = "0" * 64
        changed_bytes = json.dumps(receipt, sort_keys=True).encode()
        self.assertNotEqual(sha256(changed_bytes).digest(), sha256(healthy_bytes).digest())
        receipt_path.write_bytes(changed_bytes)
        with self.assertRaisesRegex(ValueError, "Inert source or build-input inventory differs"):
            producer.inert_image(image_path, sha256(changed_bytes).hexdigest(), sha256(image).hexdigest())
        receipt_path.write_bytes(healthy_bytes)
        self.assertEqual(producer.inert_image(
            image_path, sha256(healthy_bytes).hexdigest(), sha256(image).hexdigest()), image)

    def test_repinned_boolean_log_length_refuses_without_integer_alias(self) -> None:
        base = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="nevrotick-inert-log-type-")))
        image, receipt = write_inert_static_build(base / "build")
        image_path = base / "build/Inert.exe"
        receipt_path = base / "build/receipt.json"
        healthy_bytes = receipt_path.read_bytes()
        commands = receipt["commands"]
        self.assertIsInstance(commands, list)
        self.assertIsInstance(commands[0], dict)
        self.assertEqual(commands[0]["log_bytes"], 0)
        commands[0]["log_bytes"] = False
        changed_bytes = json.dumps(receipt, sort_keys=True).encode()
        receipt_path.write_bytes(changed_bytes)
        with self.assertRaisesRegex(ValueError, "Inert build command or log attribution differs"):
            producer.inert_image(image_path, sha256(changed_bytes).hexdigest(), sha256(image).hexdigest())
        receipt_path.write_bytes(healthy_bytes)
        self.assertEqual(producer.inert_image(
            image_path, sha256(healthy_bytes).hexdigest(), sha256(image).hexdigest()), image)

    def test_cli_refuses_repinned_receipt_for_a_different_build_command(self) -> None:
        base: Path = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="nevrotick-inert-command-")))
        build: Path = base / "build"
        image, receipt = write_inert_static_build(build)
        commands = receipt["commands"]
        self.assertIsInstance(commands, list)
        self.assertIsInstance(commands[0], dict)
        self.assertIsInstance(commands[1], dict)
        commands[0]["argv"] = commands[1]["argv"]
        changed: bytes = json.dumps(receipt, sort_keys=True).encode()
        (build / "receipt.json").write_bytes(changed)
        output: Path = base / "payload"
        argv: list[str] = [str(producer.HERE / "prepare_payload.py"),
                           "--receipt", str(build / "roles.json"), "--receipt-sha256", "0" * 64,
                           "--inert", str(build / "Inert.exe"), "--inert-sha256", sha256(image).hexdigest(),
                           "--inert-receipt-sha256", sha256(changed).hexdigest(), "--output", str(output)]
        stdout: io.StringIO = io.StringIO()
        stderr: io.StringIO = io.StringIO()
        with (patch.object(sys, "argv", argv),
              patch.object(producer, "role_images", return_value={
                  stem + ".exe": stem.encode("ascii") for stem in producer.BINS}),
              redirect_stdout(stdout), redirect_stderr(stderr),
              self.assertRaises(SystemExit) as refused):
            producer.main()
        self.assertEqual(refused.exception.code, 1)
        self.assertIn("Inert build command or log attribution differs", stderr.getvalue())
        self.assertEqual(stdout.getvalue(), "")
        self.assertFalse(output.exists())

    def test_receipt_requires_the_build_tool_library_and_wrapper_roles(self) -> None:
        base: Path = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="nevrotick-inert-roles-")))
        build: Path = base / "build"
        image, _ = write_inert_static_build(build)
        receipt_path: Path = build / "receipt.json"
        healthy: bytes = receipt_path.read_bytes()
        self.assertEqual(producer.inert_image(
            build / "Inert.exe", sha256(healthy).hexdigest(), sha256(image).hexdigest()), image)
        # Independent 1.100.0 component digests. Keep the current paths and
        # the other two tools intact to isolate a stale tool in either reader.
        previous: dict[str, str] = {
            "rust-lld": "9fe419ad20d121580a5289b36b4c32a1d4ce13cf6c5d113d71d890a1a43cdeba",
            "llvm-readobj": "867e1f5d2a6d277d4ba5d01ba8205f301d1734ff6e7bb64663e2c8aaa2b35d63",
            "llvm-objdump": "cdaa6148ae4317023a3658dba98f153b8433ca343690d35b17100dde2b985353",
        }
        case: str
        reason: str
        for case, reason in (
            ("rust-lld", "Inert build tool or library roles differ"),
            ("llvm-readobj", "Inert build tool or library roles differ"),
            ("llvm-objdump", "Inert build tool or library roles differ"),
            ("compiler", "Inert build tool or library roles differ"),
            ("library", "Inert build tool or library roles differ"),
            ("missing-crt-pdb", "Inert source or build-input inventory differs from current source"),
            ("wrong-crt-pdb-type", "Inert source or build-input inventory differs from current source"),
            ("crossed-crt-pdb", "Inert build tool or library roles differ"),
            ("warning-suppression", "Inert build command or log attribution differs"),
            ("wrapper", "Inert recorded interpreter argv differs"),
            ("limits", "Inert build limits differ"),
        ):
            with self.subTest(case=case):
                receipt: dict[str, object] = json.loads(healthy)
                inputs: object = receipt["input_sha256"]
                commands: object = receipt["commands"]
                interpreter: object = receipt["interpreter"]
                limits: object = receipt["limits"]
                self.assertIsInstance(inputs, dict)
                self.assertIsInstance(commands, list)
                self.assertIsInstance(interpreter, dict)
                self.assertIsInstance(limits, dict)
                crt_pdb: str = next(name for name in inputs if name.endswith("/inert-crt-symbols/libcmt.amd64.pdb"))
                if case == "compiler":
                    inputs["/usr/lib/llvm-18/bin/clang"] = "0" * 64
                elif case in previous:
                    tool: str = next(name for name in inputs if name.endswith("/" + case))
                    inputs[tool] = previous[case]
                elif case == "library":
                    crt: str = next(name for name in inputs if name.endswith("/crt/lib/x86_64/libcmt.lib"))
                    kernel: str = commands[2]["argv"][-1]
                    for prior in (crt, kernel):
                        replacement: str = "/other-splat/" + prior.partition("/splat/")[2]
                        inputs[replacement] = inputs.pop(prior)
                    commands[2]["argv"][-1] = "/other-splat/" + kernel.partition("/splat/")[2]
                elif case == "missing-crt-pdb":
                    del inputs[crt_pdb]
                elif case == "wrong-crt-pdb-type":
                    inputs[crt_pdb] = False
                elif case == "crossed-crt-pdb":
                    inputs[crt_pdb] = receipt["artifacts"]["Inert.pdb"]["sha256"]
                elif case == "warning-suppression":
                    commands[2]["argv"].insert(commands[2]["argv"].index("/wx") + 1, "/ignore:4099")
                elif case == "wrapper":
                    interpreter["script_argv"][0] = []
                    interpreter["process_argv"][-3] = []
                else:
                    limits["core_bytes"] = False
                changed: bytes = json.dumps(receipt, sort_keys=True).encode()
                receipt_path.write_bytes(changed)
                with self.assertRaisesRegex(ValueError, reason):
                    producer.inert_image(build / "Inert.exe", sha256(changed).hexdigest(), sha256(image).hexdigest())

        receipt_path.write_bytes(healthy)
        self.assertEqual(producer.inert_image(
            build / "Inert.exe", sha256(healthy).hexdigest(), sha256(image).hexdigest()), image)

    def test_cli_requires_independent_inert_receipt_pin_before_publication(self) -> None:
        base = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="nevrotick-inert-pin-")))
        image, _ = write_inert_static_build(base / "build")
        output = base / "payload"
        argv = [str(producer.HERE / "prepare_payload.py"),
                "--receipt", str(base / "roles.json"), "--receipt-sha256", "0" * 64,
                "--inert", str(base / "build/Inert.exe"), "--inert-sha256", sha256(image).hexdigest(),
                "--output", str(output)]
        stdout = io.StringIO()
        stderr = io.StringIO()
        with (patch.object(sys, "argv", argv), redirect_stdout(stdout), redirect_stderr(stderr),
              self.assertRaises(SystemExit) as refused):
            producer.main()
        self.assertEqual(refused.exception.code, 2)
        self.assertEqual(stdout.getvalue(), "")
        self.assertIn("--inert-receipt-sha256", stderr.getvalue())
        self.assertFalse(output.exists())

    def test_receipt_tamper_and_crossed_pdb_refuse(self) -> None:
        base = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="nevrotick-inert-pair-")))
        image, receipt = write_inert_static_build(base / "build")
        image_path = base / "build/Inert.exe"
        receipt_path = base / "build/receipt.json"
        original_pin = sha256(receipt_path.read_bytes()).hexdigest()
        receipt_path.write_bytes(receipt_path.read_bytes() + b" ")
        with self.assertRaisesRegex(ValueError, "Inert build receipt SHA-256 differs"):
            producer.inert_image(image_path, original_pin, sha256(image).hexdigest())
        receipt_path.write_bytes(json.dumps(receipt, sort_keys=True).encode())
        (base / "build/Inert.pdb").write_bytes(_pdb(guid=_OBSERVE_GUID))
        with self.assertRaisesRegex(ValueError, "Windows PDB GUID or age differs"):
            producer.inert_image(image_path, sha256(receipt_path.read_bytes()).hexdigest(),
                                 sha256(image).hexdigest())


def shared_product_fixture() -> dict[str, str]:
    """Select every producer path but give the historical test pair independently derived bytes."""
    import verify

    product: dict[str, str] = verify.admit_product(producer.ROOT)[1]
    for required in ("scripts/verify.py", "scripts/check-environment.py", "crates/nevrotick-ui/src/native_tray.rs"):
        if required not in product:
            raise AssertionError("missing shared fixture input")
    return {name: sha256(name.encode("utf-8")).hexdigest() for name in product}


def write_guarded_role_export(linked: Path) -> tuple[
    dict[str, bytes], dict[str, dict[str, object]], dict[str, object],
]:
    """Write two distinct inert PE/PDB pairs and their baseline sidecars."""
    linked.mkdir(mode=0o700)
    logical: Path = producer.RECEIPTS.relative_to(producer.ROOT) / linked.name
    images: dict[str, bytes] = {}
    rows: dict[str, dict[str, object]] = {}
    for stem, guid in zip(producer.BINS, (_UI_GUID, _OBSERVE_GUID), strict=True):
        image_name: str = stem + ".exe"
        map_stem: str = stem.replace("-", "_")
        pdb_name: str = map_stem + ".pdb"
        pe: bytearray = _image(3, pdb_path=pdb_name, guid=guid)
        struct.pack_into("<I", pe, 0x98 + 16, 0x1010)
        image: bytes = bytes(pe)
        pdb: bytes = bytes(_pdb(guid=guid))
        mapping: bytes = (
            f" {map_stem}\n\n"
            " Preferred load address is 0000000140000000\n\n"
            "  Address         Publics by Value              Rva+Base               Lib:Object\n\n"
            " 0001:00000010 nevrotick_service_entry 0000000140001010 service-entry.obj\n"
            " 0001:00000030 mainCRTStartup 0000000140001030 msvcrt:exe_main.obj\n"
            "\n entry point at         0001:00000010\n"
        ).encode("ascii")
        (linked / image_name).write_bytes(image)
        (linked / pdb_name).write_bytes(pdb)
        (linked / (map_stem + ".map")).write_bytes(mapping)
        images[image_name] = image
        # Literal expectations from the COFF, load-config and CodeView fixture
        # above. Do not use the reader under test to manufacture a receipt.
        identity: str = str(UUID(bytes_le=guid))
        role: str = stem.removeprefix("nevrotick-lab-s02-")
        owner: str = "scripts/cross-link-service-fixture.py:run"
        rows[stem] = {
            "image": (logical / image_name).as_posix(), "image_sha256": sha256(image).hexdigest(),
            "pdb": (logical / pdb_name).as_posix(), "pdb_sha256": sha256(pdb).hexdigest(),
            "pdb_identity": {"guid": identity, "age": 1, "sha256": sha256(pdb).hexdigest()},
            "raw_pe": {
                "machine": "AMD64", "format": "PE32+", "subsystem": "console",
                "image_sha256": sha256(image).hexdigest(), "dll_characteristics": 0x4160,
                "file_characteristics": 0x22, "sections": 1, "relocations_bytes": 12,
                "dependent_load_flags": 0xA00, "guard_flags": 0x10000500, "guard_function_count": 2,
                "extended_dll_characteristics": 3, "codeview_path": pdb_name,
                "codeview_guid": identity, "codeview_age": 1,
                "limit": "Static image declarations only; no native mitigation or service behavior is qualified.",
                "baseline_entry": {
                    "entry_rva": 0x1010, "crt_startup_rva": 0x1030,
                    "image_base": 0x140000000, "tls_callback_table_rva": 0,
                    "direct_import_modules": [], "map_sha256": sha256(mapping).hexdigest(),
                },
            },
            "source_role": {
                "role": "lab-" + role, "artifact": image_name, "package": "nevrotick-windows-service-fixture",
                "cargo_manifest": "tools/windows-service-fixture/Cargo.toml",
                "entry_source": f"tools/windows-service-fixture/src/bin/{role}.rs",
                "cargo_target": "declared-bin", "required_features": [], "subsystem": "console",
                "source_state": "fixture", "activation_owner": "SCM-laboratory-controller",
                "entry_scope": "rust-entry-source-only", "preentry_owner": owner,
                "runtime_policy": "pending-complete-role-qualification",
            },
            "selected_preentry_owner": owner,
        }
    entry_object: bytes = b"fixture guard object"
    (linked / "service-entry.obj").write_bytes(entry_object)
    report: dict[str, object] = {
        "status": "passed", "lane": "link", "bookends_passed": True, "index_bytes_unchanged": True,
        "artifacts": rows, "baseline_entry": {"object_sha256": sha256(entry_object).hexdigest()},
    }
    return images, rows, report


def _stager_child() -> None:
    """Run one real CLI in a fresh interpreter with only upstream fixtures and a selected flush fault."""
    import runpy

    fault: str = sys.argv.pop(1)
    sys.argv.pop(0)  # Replace -c with the selected command name.
    output: Path = Path(sys.argv[sys.argv.index("--output") + 1])
    parent: os.stat_result = output.parent.stat()
    flush: Callable[[int], None] = os.fsync

    def flush_until_rename(descriptor: int) -> None:
        """Fail only the output parent's acknowledgement after the real rename."""
        if output.is_dir() and os.path.samestat(parent, os.fstat(descriptor)):
            raise OSError(errno.EIO, "fixture parent flush refusal")
        flush(descriptor)

    if fault == "flush":
        os.fsync = flush_until_rename
    if sys.argv[0] == "prepare_payload.py":
        runpy.run_path(str(producer.HERE / sys.argv[0]), run_name="__main__")
        return
    if sys.argv[0] == "prepare_artwork_payload.py":
        import prepare_artwork_payload as artwork

        handoff: Path = Path(sys.argv[sys.argv.index("--handoff") + 1])
        report: dict[str, object] = json.loads((handoff.parent / "fixture-handoff.json").read_bytes())
        with (patch.object(artwork, "INERT_SHA256", sha256(b"fixture executable").hexdigest()),
              patch.object(artwork.verify, "inspect_msix_handoff", return_value=report)):
            raise SystemExit(artwork.main())
    if sys.argv[0] == "prepare_artwork_pri.py":
        from check_artwork_package import ART
        import prepare_artwork_pri as pri

        recipe: Path = Path(sys.argv[sys.argv.index("--recipe") + 1])
        inventory: bytes = (recipe / "input-set.json").read_bytes()
        files: dict[str, dict[str, str | int]] = json.loads(inventory)["files"]
        leaves: dict[str, bytes] = {name: name.encode("ascii") for name in ART}
        with (patch.multiple(pri, INPUT_SET_SHA256=sha256(inventory).hexdigest(),
                             CONFIG_SHA256=files["priconfig.xml"]["sha256"],
                             MAKEPRI_SHA256=files["tools/makepri.exe"]["sha256"]),
              patch.object(pri, "handoff_snapshot", return_value=(leaves, b"", "b" * 64, None))):
            raise SystemExit(pri.main())
    raise AssertionError("unexpected staging command")


def check_stager_exits(
    case: unittest.TestCase, argv: list[str], known_files: dict[str, bytes], report_entry: tuple[str, str],
) -> None:
    """Inspect each child's final status and real output before removing its private parent."""
    driver: str = (
        "import sys\nsys.path.insert(0, sys.argv.pop(1))\n"
        "from test_prepare_payload import _stager_child\n_stager_child()"
    )
    for status, lost_stderr in ((0, False), (1, False), (1, True), (2, False), (2, True),
                                (3, False), (3, True), (4, False), (4, True)):
        with (case.subTest(status=status, lost_stderr=lost_stderr),
              tempfile.TemporaryDirectory() as directory, open("/dev/full", "wb") as full):
            parent: Path = Path(directory)
            output: Path = parent / "output"
            args: list[str] = [*argv, "--output", str(output)]
            if status == 1:
                output.mkdir(mode=0o700)
                (output / "existing").write_bytes(b"preserve")
            if status == 2:
                args.append("--unknown-option")
            result: subprocess.CompletedProcess[bytes] = subprocess.run([
                sys.executable, "-I", "-X", "dev", "-Werror", "-B", "-c", driver,
                str(producer.HERE), "flush" if status == 3 else "normal", *args,
            ], cwd=parent, stdout=full if status == 4 else subprocess.PIPE,
                stderr=full if lost_stderr else subprocess.PIPE, timeout=10, check=False)
            case.assertEqual(list(parent.iterdir()), [] if status == 2 else [output])
            if status == 1:
                case.assertEqual(list(output.iterdir()), [output / "existing"])
                case.assertEqual((output / "existing").read_bytes(), b"preserve")
            elif status != 2:
                for name, data in known_files.items():
                    case.assertEqual((output / name).read_bytes(), data)
            case.assertEqual(result.returncode, status, result.stderr)
            if status == 0:
                case.assertEqual(result.stderr, b"")
                case.assertTrue(result.stdout.endswith(b"\n"))
                case.assertEqual(json.loads(result.stdout)[report_entry[0]], report_entry[1])
            elif status == 4:
                if not lost_stderr:
                    case.assertIn(b"report delivery", result.stderr)
            else:
                case.assertEqual(result.stdout, b"")
                if not lost_stderr:
                    reason: bytes = {1: os.strerror(errno.EEXIST).encode(), 2: b"usage:", 3: b"unconfirmed"}[status]
                    case.assertIn(reason, result.stderr)
            if not lost_stderr:
                case.assertNotIn(b"Traceback", result.stderr)
                case.assertNotIn(os.fsencode(parent), result.stderr)


@contextmanager
def observe_input_directory_close(path: Path, *, fail: bool) -> Iterator[list[int]]:
    """Track the stager's held input and optionally report failure after actual release."""
    open_directory = producer._open_directory
    original_close = os.close
    selected: int | None = None
    attempts: list[int] = []

    def capture(directory: Path, *, private: bool = False) -> int:
        nonlocal selected
        descriptor: int = open_directory(directory, private=private)
        if directory == path:
            selected = descriptor
        return descriptor

    def release(descriptor: int) -> None:
        nonlocal selected
        if descriptor == selected:
            attempts.append(descriptor)
            if not fail:
                selected = None
            original_close(descriptor)
            if fail:
                raise OSError(errno.EIO, "private fixture close failure", str(path))
        else:
            original_close(descriptor)

    with (patch.object(producer, "_open_directory", side_effect=capture),
          patch.object(producer.os, "close", side_effect=release)):
        yield attempts


class GuardedRoleTests(unittest.TestCase):
    def setUp(self) -> None:
        root: Path = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.receipt: Path = root / "cross-fixed-roles.json"
        self.linked: Path = root / "cross-fixed-roles-artifacts"
        self.images: dict[str, bytes]
        self.rows: dict[str, dict[str, object]]
        self.report: dict[str, object]
        self.images, self.rows, self.report = write_guarded_role_export(self.linked)

    def pin(self) -> str:
        raw: bytes = json.dumps(self.report).encode("utf-8")
        self.receipt.write_bytes(raw)
        return sha256(raw).hexdigest()

    def test_legacy_roles_require_no_guard_evidence(self) -> None:
        self.report.pop("baseline_entry")
        for row in self.rows.values():
            row.pop("raw_pe")
            row.pop("pdb_identity")
            row.pop("source_role")
            row.pop("selected_preentry_owner")
        pin: str = self.pin()
        self.assertEqual(producer.role_images(self.receipt, pin), self.images)
        with self.assertRaisesRegex(ValueError, "Expected a guarded two-role link receipt"):
            producer.role_images(self.receipt, pin, require_baseline_entry=True)

    def test_stager_exit_survives_interpreter_shutdown(self) -> None:
        """Preserve the ScmFixture publication outcome even with lost output streams."""
        build: Path = self.receipt.parent / "inert-build"
        inert, _ = write_inert_static_build(build)
        pin: str = sha256(inert).hexdigest()
        check_stager_exits(self, [
            "prepare_payload.py", "--receipt", str(self.receipt), "--receipt-sha256", self.pin(),
            "--inert", str(build / "Inert.exe"), "--inert-sha256", pin,
            "--inert-receipt-sha256", sha256((build / "receipt.json").read_bytes()).hexdigest(),
        ], {**self.images, "Inert.exe": inert}, ("Inert.exe", pin))

    def test_stager_retains_role_receipt_refusal_on_input_directory_close_failure(self) -> None:
        build: Path = self.receipt.parent / "inert-build"
        inert, _ = write_inert_static_build(build)
        original_pin: str = self.pin()
        for invalid_pin, close_fails in ((False, False), (True, False), (False, True), (True, True)):
            with self.subTest(invalid_pin=invalid_pin, close_fails=close_fails):
                external: Path = Path(self.enterContext(tempfile.TemporaryDirectory()))
                output: Path = external / "payload"
                args: list[str] = [
                    "prepare_payload.py", "--receipt", str(self.receipt), "--receipt-sha256",
                    "0" * 64 if invalid_pin else original_pin, "--inert", str(build / "Inert.exe"),
                    "--inert-sha256", sha256(inert).hexdigest(), "--inert-receipt-sha256",
                    sha256((build / "receipt.json").read_bytes()).hexdigest(), "--output", str(output),
                ]
                stdout: io.StringIO = io.StringIO()
                stderr: io.StringIO = io.StringIO()
                with (patch.object(sys, "argv", args), redirect_stdout(stdout), redirect_stderr(stderr),
                      observe_input_directory_close(self.receipt.parent, fail=close_fails) as attempts):
                    if invalid_pin or close_fails:
                        with self.assertRaises(SystemExit) as refused:
                            producer.main()
                        self.assertEqual(refused.exception.code, 1)
                    else:
                        producer.main()
                self.assertEqual(len(attempts), 1)
                if not (invalid_pin or close_fails):
                    self.assertEqual(stderr.getvalue(), "")
                    self.assertEqual(json.loads(stdout.getvalue())["Inert.exe"], sha256(inert).hexdigest())
                    self.assertEqual((output / "Inert.exe").read_bytes(), inert)
                    continue
                expected: list[str] = []
                if invalid_pin:
                    expected.append("Cross-link receipt hash differs.")
                if close_fails:
                    expected.append("Payload input directory close failed.")
                self.assertEqual(stderr.getvalue().splitlines(), expected)
                self.assertEqual(stdout.getvalue(), "")
                self.assertEqual(list(external.iterdir()), [])

    def test_fresh_scmfixture_cli_requires_both_guarded_service_roles(self) -> None:
        build: Path = self.receipt.parent / "inert-build"
        inert, _ = write_inert_static_build(build)
        guarded_pin: str = self.pin()
        guarded_receipt: bytes = self.receipt.read_bytes()
        self.report.pop("baseline_entry")
        for row in self.rows.values():
            row.pop("raw_pe")
        legacy_pin: str = self.pin()
        external: Path = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="nevrotick-guarded-pack-")))
        output: Path = external / "payload"
        argv: list[str] = [sys.executable, "-I", "-B", str(producer.HERE / "prepare_payload.py"),
                           "--receipt", str(self.receipt), "--receipt-sha256", legacy_pin,
                           "--inert", str(build / "Inert.exe"), "--inert-sha256", sha256(inert).hexdigest(),
                           "--inert-receipt-sha256", sha256((build / "receipt.json").read_bytes()).hexdigest(),
                           "--output", str(output)]
        refused: subprocess.CompletedProcess[str] = subprocess.run(
            argv, capture_output=True, text=True, timeout=10, check=False,
        )
        self.assertEqual(refused.returncode, 1, refused)
        self.assertIn("Expected a guarded two-role link receipt.", refused.stderr)
        self.assertEqual(refused.stdout, "")
        self.assertFalse(output.exists())

        self.receipt.write_bytes(guarded_receipt)
        argv[argv.index("--receipt-sha256") + 1] = guarded_pin
        accepted: subprocess.CompletedProcess[str] = subprocess.run(
            argv, capture_output=True, text=True, timeout=10, check=False,
        )
        self.assertEqual(accepted.returncode, 0, accepted)
        self.assertEqual(accepted.stderr, "")
        self.assertEqual((output / "Inert.exe").read_bytes(), inert)
        for name, image in self.images.items():
            self.assertEqual((output / name).read_bytes(), image)
        package_reader.check_manifest((output / "AppxManifest.xml").read_bytes())

    def test_guarded_roles_bind_exact_sidecars_and_raw_pe_facts(self) -> None:
        pin: str = self.pin()
        self.assertEqual(producer.role_images(self.receipt, pin, require_baseline_entry=True), self.images)
        engine: str = producer.BINS[0]
        broker: str = producer.BINS[1]
        engine_map: Path = self.linked / (engine.replace("-", "_") + ".map")
        broker_map: Path = self.linked / (broker.replace("-", "_") + ".map")
        original: bytes = engine_map.read_bytes()
        crossed: bytes = broker_map.read_bytes()
        engine_map.write_bytes(crossed)
        with self.assertRaisesRegex(ValueError, "Guarded link sidecar differs"):
            producer.role_images(self.receipt, pin, require_baseline_entry=True)
        guard: dict[str, object] = self.rows[engine]["raw_pe"]["baseline_entry"]
        guard["map_sha256"] = sha256(crossed).hexdigest()
        with self.assertRaisesRegex(ValueError, "Guarded link map names a different role"):
            producer.role_images(self.receipt, self.pin(), require_baseline_entry=True)
        engine_map.write_bytes(original)
        guard["map_sha256"] = sha256(original).hexdigest()
        guard["entry_rva"] = 0x1030
        guard["crt_startup_rva"] = 0x1040
        with self.assertRaisesRegex(ValueError, "Guarded link facts differ from the held.*engine PE"):
            producer.role_images(self.receipt, self.pin(), require_baseline_entry=True)
        guard["entry_rva"] = 0x1010
        guard["crt_startup_rva"] = 0x1030
        self.assertEqual(producer.role_images(self.receipt, self.pin(), require_baseline_entry=True), self.images)

    def test_guarded_roles_require_exact_pe_pdb_and_source_declarations(self) -> None:
        engine, broker = producer.BINS
        original = deepcopy(self.rows)
        for stem, group, field, value in (
            (engine, "raw_pe", "guard_function_count", 2.0),
            (broker, "raw_pe", "image_sha256", original[engine]["image_sha256"]),
            (engine, "raw_pe", "codeview_path", "other.pdb"),
            (broker, "raw_pe", "dependent_load_flags", 0),
            (engine, "pdb_identity", "age", True),
            (broker, "pdb_identity", "sha256", original[engine]["pdb_sha256"]),
            (broker, "pdb_identity", "guid", original[engine]["pdb_identity"]["guid"]),
            (engine, "source_role", "runtime_policy", "qualified"),
            (broker, "source_role", "required_features", ["other"]),
            (engine, "", "source_role", original[broker]["source_role"]),
            (broker, "", "selected_preentry_owner", "toolchain"),
            (engine, "", "unlisted", True),
        ):
            with self.subTest(stem=stem, group=group, field=field):
                row = deepcopy(original[stem])
                target = row[group] if group else row
                target[field] = value
                self.report["artifacts"] = {**original, stem: row}
                with self.assertRaisesRegex(ValueError, "Guarded link"):
                    producer.role_images(self.receipt, self.pin(), require_baseline_entry=True)

        for missing in (("pdb_identity",), ("source_role",), ("selected_preentry_owner",),
                        ("source_role", "selected_preentry_owner")):
            with self.subTest(missing=missing):
                self.report["artifacts"] = {
                    stem: {key: value for key, value in row.items() if key not in missing}
                    for stem, row in original.items()
                }
                with self.assertRaisesRegex(ValueError, "Guarded link"):
                    producer.role_images(self.receipt, self.pin(), require_baseline_entry=True)
        self.report["artifacts"] = original
        self.assertEqual(producer.role_images(self.receipt, self.pin(), require_baseline_entry=True), self.images)

    def test_guarded_roles_refuse_missing_source_policy_before_image_reads(self) -> None:
        pin: str = self.pin()
        empty: Path = self.receipt.parent
        logical: Path = producer.RECEIPTS.relative_to(producer.ROOT)
        with (patch.object(producer, "ROOT", empty), patch.object(producer, "RECEIPTS", empty / logical),
              patch.object(producer, "read_export_pair") as read_pair):
            with self.assertRaisesRegex(ValueError, "Guarded link source role policy unavailable"):
                producer.role_images(self.receipt, pin, require_baseline_entry=True)
            read_pair.assert_not_called()

    def test_guarded_roles_bind_all_selected_source_pins(self) -> None:
        expected: dict[str, str] = shared_product_fixture()
        sources: dict[str, str] = {**expected, "tools/windows-service-fixture/msix/service_entry.c": "c" * 64}
        self.report["source_sha256"] = sources
        self.assertEqual(producer.role_images(
            self.receipt, self.pin(), require_baseline_entry=True, matching_sources=expected,
        ), self.images)
        for omitted in ("scripts/verify.py", "scripts/check-environment.py", "crates/nevrotick-ui/src/native_tray.rs"):
            with self.subTest(both_omit=omitted):
                partial: dict[str, str] = expected.copy()
                del partial[omitted]
                self.report["source_sha256"] = partial
                with self.assertRaisesRegex(ValueError, "Service role source pins differ"):
                    producer.role_images(self.receipt, self.pin(), require_baseline_entry=True, matching_sources=partial)
        self.report["source_sha256"] = sources
        name: str
        altered: dict[str, str] | None
        for name, altered in (
            ("changed-required-pin", {**sources, "Cargo.lock": "d" * 64}),
            ("missing-required-pin", {"Cargo.lock": sources["Cargo.lock"]}),
            ("missing-source-map", None),
        ):
            with self.subTest(name=name):
                if altered is None:
                    del self.report["source_sha256"]
                else:
                    self.report["source_sha256"] = altered
                pin: str = self.pin()
                with self.assertRaisesRegex(ValueError, "Service role source pins differ from the selected UI build"):
                    producer.role_images(self.receipt, pin, require_baseline_entry=True, matching_sources=expected)
                self.assertEqual(producer.role_images(self.receipt, pin, require_baseline_entry=True), self.images)

    def test_guarded_staging_rejects_a_repinned_map_with_crt_outside_the_image(self) -> None:
        engine: str = producer.BINS[0]
        map_path: Path = self.linked / (engine.replace("-", "_") + ".map")
        original: bytes = map_path.read_bytes()
        self.assertEqual(producer.role_images(self.receipt, self.pin(), require_baseline_entry=True), self.images)

        # Keep the role name, gate, PE and PDB. Change the held map and the
        # receipt together so both digest checks succeed and the PE must decide.
        relocated: bytes = original.replace(b"0001:00000030 mainCRTStartup 0000000140001030",
                                            b"0001:00001000 mainCRTStartup 0000000140002000")
        self.assertNotEqual(relocated, original)
        map_path.write_bytes(relocated)
        guard: dict[str, object] = self.rows[engine]["raw_pe"]["baseline_entry"]
        guard["map_sha256"] = sha256(relocated).hexdigest()
        guard["crt_startup_rva"] = 0x2000
        with self.assertRaisesRegex(ValueError, "mainCRTStartup lies outside the image"):
            producer.role_images(self.receipt, self.pin(), require_baseline_entry=True)

    def test_guarded_roles_require_a_complete_public_symbol_row(self) -> None:
        engine: str = producer.BINS[0]
        map_path: Path = self.linked / (engine.replace("-", "_") + ".map")
        original: bytes = map_path.read_bytes()
        crt: bytes = b" 0001:00000030 mainCRTStartup 0000000140001030"
        valid: bytes = crt + b" msvcrt:exe_main.obj"
        incomplete: bytes = crt + b" \t"
        malformed_ending: bytes = valid + b"\r\r\n"
        wide_separator: bytes = crt + b" \t" * 8192 + b"msvcrt:exe_main.obj"
        self.assertIn(valid, original)
        guard: dict[str, object] = self.rows[engine]["raw_pe"]["baseline_entry"]

        changed: bytes
        valid_crt_present: bool
        for changed, valid_crt_present in (
            (original.replace(valid, incomplete + b"\r\n" + wide_separator), True),
            (original.replace(valid, incomplete), False),
            (original.replace(valid, malformed_ending + valid), True),
            (original.replace(valid + b"\n", malformed_ending), False),
        ):
            with self.subTest(map_bytes=len(changed), valid_crt_present=valid_crt_present):
                map_path.write_bytes(changed)
                guard["map_sha256"] = sha256(changed).hexdigest()
                pin: str = self.pin()
                if valid_crt_present:
                    self.assertEqual(producer.role_images(self.receipt, pin, require_baseline_entry=True), self.images)
                else:
                    with self.assertRaisesRegex(ValueError, "mainCRTStartup public symbol is absent or ambiguous"):
                        producer.role_images(self.receipt, pin, require_baseline_entry=True)


class PublicationTests(unittest.TestCase):
    def setUp(self):
        self.parent = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.output = self.parent / "result"
        self.payload = {"first": b"one", "Assets/second": b"two"}

    def assert_complete(self):
        actual = {path.relative_to(self.output).as_posix(): path.read_bytes()
                  for path in self.output.rglob("*") if path.is_file()}
        self.assertEqual(actual, self.payload)
        self.assertEqual(list(self.parent.iterdir()), [self.output])

    def test_write_failure_leaves_final_slot_absent_and_retry_works(self):
        write_payload = producer._write_payload

        def fail_after_previous_write(staging, name, content):
            self.assertFalse(self.output.exists())
            if name == "Assets/second":
                self.assertIn("first", os.listdir(staging))
                raise OSError(errno.EFBIG, "fixture write refusal")
            write_payload(staging, name, content)

        with patch.object(producer, "_write_payload", fail_after_previous_write):
            with self.assertRaises(OSError) as failure:
                producer.stage_payload(self.output, self.payload, None)
        self.assertEqual(failure.exception.errno, errno.EFBIG)
        self.assertEqual(list(self.parent.iterdir()), [])
        producer.stage_payload(self.output, self.payload, None)
        self.assert_complete()

    def test_late_empty_destination_keeps_original_inode(self):
        publish = producer.publish_new
        created = []

        def publish_beside_contender(parent, temporary, name):
            self.assertFalse(self.output.exists())
            os.mkdir(name, 0o700, dir_fd=parent)
            created.append(self.output.stat().st_ino)
            publish(parent, temporary, name)

        with patch.object(producer, "publish_new", publish_beside_contender):
            with self.assertRaises(FileExistsError):
                producer.stage_payload(self.output, self.payload, None)
        self.assertEqual(created, [self.output.stat().st_ino])
        self.assertEqual(list(self.output.iterdir()), [])
        self.assertEqual(list(self.parent.iterdir()), [self.output])

    def test_cleanup_failure_preserves_the_original_write_failure(self):
        with patch.object(producer, "_write_payload", side_effect=OSError(errno.EFBIG, "write")):
            with patch.object(producer, "_remove_staging", side_effect=OSError(errno.EIO, "cleanup")):
                with self.assertRaises(OSError) as failure:
                    producer.stage_payload(self.output, self.payload, None)
        self.assertEqual(failure.exception.errno, errno.EFBIG)
        self.assertEqual(len(failure.exception.__notes__), 1)
        self.assertIn("cleanup", failure.exception.__notes__[0])
        self.assertFalse(self.output.exists())

    def test_parent_flush_error_retains_complete_published_tree(self):
        flush = os.fsync
        parent = self.parent.stat()

        def fail_final_flush(fd):
            current = os.fstat(fd)
            if (current.st_dev, current.st_ino) == (parent.st_dev, parent.st_ino):
                self.assertTrue(self.output.is_dir())
                raise OSError(errno.EIO, "fixture parent flush refusal")
            flush(fd)

        with patch.object(os, "fsync", fail_final_flush):
            with self.assertRaises(producer.PublicationUncertainError):
                producer.stage_payload(self.output, self.payload, None)
        self.assert_complete()
        with self.assertRaises(FileExistsError):
            producer.stage_payload(self.output, {"different": b"new"}, None)
        self.assert_complete()

    def test_parent_moved_at_rename_preserves_committed_tree_and_reports_uncertainty(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root: Path = Path(directory)
            parent_path: Path = root / "requested"
            moved_path: Path = root / "moved"
            output: Path = parent_path / "payload"
            parent_path.mkdir()
            publish: Callable[[int, str, str], None] = producer.publish_new

            def move_then_publish(parent: int, temporary: str, name: str) -> None:
                parent_path.rename(moved_path)
                parent_path.mkdir()
                (parent_path / "sentinel").write_bytes(b"keep")
                publish(parent, temporary, name)

            with patch.object(producer, "publish_new", move_then_publish):
                with self.assertRaises(producer.PublicationUncertainError):
                    producer.stage_payload(output, self.payload, None)

            self.assertEqual({item.name for item in parent_path.iterdir()}, {"sentinel"})
            self.assertEqual((parent_path / "sentinel").read_bytes(), b"keep")
            committed: Path = moved_path / output.name
            self.assertEqual(list(moved_path.iterdir()), [committed])
            self.assertEqual({
                item.relative_to(committed).as_posix(): item.read_bytes()
                for item in committed.rglob("*") if item.is_file()
            }, self.payload)

    def test_replaced_final_slot_preserves_both_objects_and_reports_uncertainty(self) -> None:
        publish: Callable[[int, str, str], None] = producer.publish_new
        committed: Path = self.parent / "moved"

        def publish_then_replace(parent: int, temporary: str, name: str) -> None:
            publish(parent, temporary, name)
            self.output.rename(committed)
            self.output.mkdir()
            (self.output / "sentinel").write_bytes(b"keep")

        with patch.object(producer, "publish_new", publish_then_replace):
            with self.assertRaises(producer.PublicationUncertainError):
                producer.stage_payload(self.output, self.payload, None)

        self.assertEqual(list(self.output.iterdir()), [self.output / "sentinel"])
        self.assertEqual((self.output / "sentinel").read_bytes(), b"keep")
        self.assertEqual({
            item.relative_to(committed).as_posix(): item.read_bytes()
            for item in committed.rglob("*") if item.is_file()
        }, self.payload)

    def test_close_error_after_confirmed_path_preserves_complete_output(self) -> None:
        close: Callable[[int], None] = os.close
        publish: Callable[[int, str, str], None] = producer.publish_new
        original_parent: int | None = None

        def retain_parent_and_publish(parent: int, temporary: str, name: str) -> None:
            nonlocal original_parent
            original_parent = parent
            publish(parent, temporary, name)

        def close_then_fail(descriptor: int) -> None:
            close(descriptor)
            if descriptor == original_parent:
                self.assertTrue(self.output.is_dir())
                raise OSError(errno.EIO, "fixture parent release refusal")

        with (
            patch.object(producer, "publish_new", retain_parent_and_publish),
            patch.object(os, "close", close_then_fail),
        ):
            with self.assertRaises(producer.PublicationUncertainError) as failure:
                producer.stage_payload(self.output, self.payload, None)
        self.assertIn("fixture parent release refusal", " ".join(failure.exception.__notes__))
        self.assert_complete()

    def test_pack_group_flush_covers_nested_entries_before_rename(self):
        sdk = self.parent / "source-sdk"
        sdk.mkdir()
        (sdk / "tool.exe").write_bytes(b"fixture")
        pins = {"tool.exe": sha256(b"fixture").hexdigest()}
        flush = os.fsync

        def fail_complete_payload_group(fd):
            if stat.S_ISDIR(os.fstat(fd).st_mode) and set(os.listdir(fd)) == {"first", "Assets"}:
                self.assertFalse(self.output.exists())
                raise OSError(errno.EIO, "fixture pack payload directory flush refusal")
            flush(fd)

        with patch.object(producer, "SDK_SHA256", pins):
            with patch.object(os, "fsync", fail_complete_payload_group):
                with self.assertRaisesRegex(OSError, "pack payload directory flush refusal"):
                    producer.stage_payload(self.output, self.payload, sdk)
            self.assertEqual(list(self.parent.iterdir()), [sdk])
            producer.stage_payload(self.output, self.payload, sdk)
        self.assertEqual((self.output / "payload/Assets/second").read_bytes(), b"two")
        self.assertEqual((self.output / "sdk/tool.exe").read_bytes(), b"fixture")


class EventResourceTests(SourceFixture):
    """Use the real generation, CLI arguments, receipt checks and staging boundary."""

    def setUp(self):
        super().setUp()
        self.resource_name = "nevrotick-test-events.dll"
        self.provider_guid = "407b0d7f-0220-4ca1-9e6b-d0a6c0d33380"
        self.event_source = self.record.with_name("events.toml")
        self.event_source.write_text(self.original_record.replace("[fields]", (
            '[diagnostics.event_provider]\n'
            'name = "NevroTick-TestService"\n'
            f'guid = "{self.provider_guid}"\n'
            f'package_resource_file = "{self.resource_name}"\n\n'
            '[fields]'
        ), 1), encoding="utf-8")
        self.require_success(self.cli("generate", "--source", str(self.event_source), output=self.output))
        self.build = self.base / "resource-build"
        self.build.mkdir()
        self.receipt = self.build / "receipt.json"
        self.image = b"inert synthetic image bytes"
        self.image_path = self.build / self.resource_name
        self.image_path.write_bytes(self.image)
        self.readback = {"provider_guid": self.provider_guid, "message_ids": [0x40000001]}
        self.receipt_record = {
            "schema_version": 1,
            "status": "linked-and-read-back",
            "target": "x86_64-pc-windows-msvc",
            "manifest_sha256": sha256((self.output / "authoring/service-events.man").read_bytes()).hexdigest(),
            "generation_receipt_sha256": sha256((self.output / "receipt.json").read_bytes()).hexdigest(),
            "file": self.resource_name,
            "bytes": len(self.image),
            "sha256": sha256(self.image).hexdigest(),
            "readback": self.readback,
        }
        self.write_receipt()
        self.inert_build = self.base / "inert-build"
        write_inert_static_build(self.inert_build)
        self.inert = self.inert_build / "Inert.exe"
        self.pack = self.base / "pack"
        self.role_images = {name + ".exe": name.encode() for name in producer.BINS}

    def write_receipt(self, **changes):
        self.receipt.write_bytes(json.dumps({**self.receipt_record, **changes}).encode())

    def event_options(self, receipt_hash=None):
        return ["--event-resource-build", str(self.build),
                "--event-resource-receipt-sha256", receipt_hash or sha256(self.receipt.read_bytes()).hexdigest(),
                "--event-resource-generation", str(self.output),
                "--event-resource-source-root", str(self.root),
                "--event-resource-source", str(self.event_source)]

    def run_pack(self, options, *, exit_code=None, output=None, synthetic_readback=True):
        args = [str(producer.HERE / "prepare_payload.py"),
                "--receipt", str(self.base / "roles/unused.json"), "--receipt-sha256", "0" * 64,
                "--inert", str(self.inert), "--inert-sha256", sha256(self.inert.read_bytes()).hexdigest(),
                "--inert-receipt-sha256", sha256((self.inert_build / "receipt.json").read_bytes()).hexdigest(),
                "--output", str(output or self.pack), *options]
        stdout, stderr = io.StringIO(), io.StringIO()
        with (
            patch.object(sys, "argv", args),
            patch.object(producer, "role_images", return_value=dict(self.role_images)),
            redirect_stdout(stdout),
            redirect_stderr(stderr),
            self._resource_readers(synthetic_readback),
        ):
            if exit_code is None:
                producer.main()
            else:
                with self.assertRaises(SystemExit) as outcome:
                    producer.main()
                self.assertEqual(outcome.exception.code, exit_code, stderr.getvalue())
                self.assertEqual(stdout.getvalue(), "")
        return stdout.getvalue(), stderr.getvalue()

    @contextmanager
    def _resource_readers(self, synthetic_readback):
        """Substitute only successful parsing of the synthetic image when selected."""
        if not synthetic_readback:
            yield
            return
        leaves = {(11, 1, 1033): b"synthetic message"}

        def read_image(image):
            self.assertEqual(image, self.image)
            return leaves

        def verify(provider, observed_leaves):
            self.assertEqual(provider.guid, self.provider_guid)
            self.assertEqual(observed_leaves, leaves)
            return self.readback

        with (patch.object(producer, "read_resource_dll", read_image),
              patch.object(producer, "verify_event_resources", verify)):
            yield

    def test_explicit_resource_enters_only_the_payload_inventory(self):
        default = self.base / "default"
        default_report, _ = self.run_pack([], output=default)
        self.assertNotIn(self.resource_name, json.loads(default_report))
        self.assertEqual(set(json.loads(default_report)), {
            *self.role_images, "AppxManifest.xml", "Inert.exe", "Assets/PackageLogo.png",
            "Assets/Square44x44Logo.png", "Assets/Square150x150Logo.png",
        })

        sdk = self.base / "sdk-source"
        sdk.mkdir()
        (sdk / "test-tool.exe").write_bytes(b"inert sdk tool")
        with patch.object(producer, "SDK_SHA256", {"test-tool.exe": sha256(b"inert sdk tool").hexdigest()}):
            selected_report, _ = self.run_pack([*self.event_options(), "--sdk-source", str(sdk)])
        self.assertEqual((self.pack / "payload" / self.resource_name).read_bytes(), self.image)
        expected = {**json.loads(default_report), self.resource_name: sha256(self.image).hexdigest()}
        published = json.loads((self.pack / "input-set.json").read_bytes())
        self.assertEqual(published["payload"], expected)
        self.assertEqual(json.loads(selected_report)["payload"], expected)
        self.assertEqual({path.relative_to(self.pack / "payload").as_posix()
                          for path in (self.pack / "payload").rglob("*") if path.is_file()}, expected.keys())

    def test_incomplete_event_selection_refuses_before_publication(self):
        options = self.event_options()
        for start in range(0, 8, 2):
            with self.subTest(missing=options[start]):
                _, stderr = self.run_pack(options[:start] + options[start + 2:], exit_code=2)
                self.assertIn("require", stderr)
        self.run_pack(options[-2:], exit_code=2)
        self.assertFalse(self.pack.exists())

    def test_resealed_receipt_cannot_replace_link_and_readback_facts(self):
        for changes, reason in (
            ({"status": "compiled"}, "receipt profile"),
            ({"schema_version": True}, "receipt profile"),
            ({"target": "aarch64-pc-windows-msvc"}, "receipt profile"),
            ({"manifest_sha256": "0" * 64}, "generation"),
            ({"generation_receipt_sha256": "0" * 64}, "generation"),
            ({"file": "other.dll"}, "receipt profile"),
            ({"bytes": float(len(self.image))}, "DLL size or digest"),
            ({"sha256": "0" * 64}, "DLL size or digest"),
            ({"readback": {**self.readback, "message_ids": [float(0x40000001)]}}, "readback"),
        ):
            with self.subTest(changes=changes):
                self.write_receipt(**changes)
                _, stderr = self.run_pack(self.event_options(), exit_code=1)
                self.assertIn(reason, stderr)
                self.assertFalse(self.pack.exists())

    def test_readback_and_input_custody_fail_without_touching_output(self):
        self.pack.mkdir()
        (self.pack / "prior").write_bytes(b"previous contents")
        options = self.event_options()
        _, stderr = self.run_pack(options, synthetic_readback=False, exit_code=1)
        self.assertIn("Event resource:", stderr)

        _, stderr = self.run_pack(self.event_options("0" * 64), exit_code=1)
        self.assertIn("receipt SHA-256", stderr)

        extra = self.build / "private.txt"
        extra.write_bytes(b"exclude from package")
        _, stderr = self.run_pack(options, exit_code=1)
        self.assertIn("build inventory", stderr)
        extra.unlink()

        moved = self.base / "moved.dll"
        self.image_path.rename(moved)
        self.image_path.symlink_to(moved)
        self.run_pack(options, exit_code=1)
        self.image_path.unlink()
        os.link(moved, self.image_path)
        _, stderr = self.run_pack(options, exit_code=1)
        self.assertIn("output-file-custody", stderr)
        self.assertEqual(list(self.pack.iterdir()), [self.pack / "prior"])
        self.assertEqual((self.pack / "prior").read_bytes(), b"previous contents")

    def test_changed_generation_and_ambiguous_receipt_are_refused(self):
        options = self.event_options()
        manifest = self.output / "authoring/service-events.man"
        original = manifest.read_bytes()
        manifest.write_bytes(original + b"\n")
        _, stderr = self.run_pack(options, exit_code=1)
        self.assertIn("output-content-mismatch", stderr)
        manifest.write_bytes(original)

        receipt = self.receipt.read_bytes()
        self.receipt.write_bytes(b'{"file":"other.dll",' + receipt[1:])
        _, stderr = self.run_pack(self.event_options(), exit_code=1)
        self.assertIn("delivery-duplicate-json-key", stderr)
        self.assertFalse(self.pack.exists())

    def test_publication_writes_the_checked_snapshot_after_input_changes(self):
        stage_payload = producer.stage_payload

        def change_source_after_readback(output, payload, sdk_source):
            self.image_path.write_bytes(b"different on disk")
            return stage_payload(output, payload, sdk_source)

        with patch.object(producer, "stage_payload", change_source_after_readback):
            report, _ = self.run_pack(self.event_options())
        self.assertEqual(json.loads(report)[self.resource_name], sha256(self.image).hexdigest())
        self.assertEqual((self.pack / self.resource_name).read_bytes(), self.image)
        self.assertEqual(self.image_path.read_bytes(), b"different on disk")
