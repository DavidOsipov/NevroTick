"""Exercise the exact unsigned-to-signing-output comparison with inert files."""

from hashlib import sha256
import json
from pathlib import Path
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest


ROOT: Path = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from metadata.check_signed_event_resource import SigningLayout, compare_event_resource
from metadata.event_resource_pe import read_resource_dll
from metadata.pipeline.contract import MetadataError


def resource_image(message: bytes = b"HELLO WORLD") -> bytes:
    """Author two inert leaves in the selected LLD PE32+ resource layout."""
    result: bytearray = bytearray(1024)
    result[:120] = bytes.fromhex(
        "4d5a780001000000040000000000000000000000000000004000000000000000"
        "0000000000000000000000000000000000000000000000000000000078000000"
        "0e1fba0e00b409cd21b8014ccd21546869732070726f6772616d2063616e6e6f"
        "742062652072756e20696e20444f53206d6f64652e240000"
    )
    struct.pack_into("<4sHHIIIHH", result, 120, b"PE\0\0", 0x8664, 1, 0, 0, 0, 240, 0x2022)
    struct.pack_into("<HBBIIIIIQ", result, 144, 0x20B, 14, 0, 0, 512, 0, 0, 0, 0x180000000)
    struct.pack_into("<II6HIIIIHH4QII", result, 176, 4096, 512, 6, 0, 0, 0, 6, 0,
                     0, 8192, 512, 0, 2, 0x160, 0x100000, 0x1000, 0x100000, 0x1000, 0, 16)
    struct.pack_into("<II", result, 272, 4096, 216)
    struct.pack_into("<8sIIIIIIHHI", result, 384, b".rsrc", 216, 4096, 512, 512, 0, 0, 0, 0, 0x40000040)

    base: int = 512
    struct.pack_into("<IIIHHIIII", result, base, 0, 0, 0, 1, 1, 0x80000020, 0x8000003C, 11, 0x8000006C)
    name: bytes = "WEVT_TEMPLATE".encode("utf-16-le")
    struct.pack_into("<H", result, base + 32, len(name) // 2)
    result[base + 34 : base + 60] = name
    for offset, key, pointer in (
        (60, 1, 0x80000054), (84, 0x409, 156), (108, 1, 0x80000084), (132, 0x409, 172),
    ):
        struct.pack_into("<IIIHHII", result, base + offset, 0, 0, 0, 0, 1, key, pointer)
    struct.pack_into("<IIIIIIII", result, base + 156, 4096 + 192, 8, 0, 0, 4096 + 200, len(message), 0, 0)
    result[base + 192 : base + 200] = b"TEMPLATE"
    result[base + 200 : base + 200 + len(message)] = message
    return bytes(result)


def signing_layout(original: bytes) -> bytes:
    """Model the layout only. The opaque bytes are a test marker."""
    candidate: bytearray = bytearray(original)
    certificate: bytes = struct.pack("<IHH", 16, 0x0200, 0x0002) + b"TESTONLY"
    struct.pack_into("<I", candidate, 208, 0x1234)
    struct.pack_into("<II", candidate, 288, len(original), len(certificate))
    return bytes(candidate) + certificate


def compare(original: bytes, candidate: bytes) -> SigningLayout:
    return compare_event_resource(original, candidate, unsigned_sha256=sha256(original).hexdigest(),
                                  candidate_sha256=sha256(candidate).hexdigest())


class EventResourceSigningTests(unittest.TestCase):
    def test_exact_layout_and_separate_unsigned_reader(self) -> None:
        original: bytes = resource_image()
        candidate: bytes = signing_layout(original)
        self.assertEqual(read_resource_dll(original), {
            (11, 1, 1033): b"HELLO WORLD", ("WEVT_TEMPLATE", 1, 1033): b"TEMPLATE",
        })
        with self.assertRaises(MetadataError):
            read_resource_dll(candidate)
        self.assertEqual(compare(original, candidate), {
            "status": "event-resource-signing-layout-checked",
            "signature_verification": "not-run",
            "unsigned": {"bytes": 1024, "sha256": sha256(original).hexdigest()},
            "candidate": {"bytes": 1040, "sha256": sha256(candidate).hexdigest()},
            "certificate_offset": 1024,
            "certificate_bytes": 16,
        })

    def test_repinning_a_different_image_cannot_substitute_resource_or_header_bytes(self) -> None:
        original: bytes = resource_image()
        other: bytes = resource_image(b"OTHER VALUE")
        self.assertEqual(read_resource_dll(other)[(11, 1, 1033)], b"OTHER VALUE")
        with self.assertRaisesRegex(MetadataError, "changes bytes outside the signing fields"):
            compare(original, signing_layout(other))
        candidate: bytes = signing_layout(original)
        for offset in (148, 252, 425, 900):
            with self.subTest(offset=offset):
                changed: bytearray = bytearray(candidate)
                changed[offset] = 1
                with self.assertRaisesRegex(MetadataError, "changes bytes outside the signing fields"):
                    compare(original, bytes(changed))
        with self.assertRaisesRegex(MetadataError, "resource-only DLL file header"):
            wrong: bytearray = bytearray(original)
            wrong[127] = 2
            compare(bytes(wrong), signing_layout(bytes(wrong)))

    def test_table_must_match_the_exact_appended_extent_and_entry(self) -> None:
        original: bytes = resource_image()
        candidate: bytes = signing_layout(original)
        for invalid in (candidate[:-1], candidate + b"extra", original):
            with self.subTest(length=len(invalid)):
                with self.assertRaisesRegex(MetadataError, "certificate table"):
                    compare(original, invalid)
        for offset, format_code, value in ((288, "<I", 1016), (292, "<I", 8), (1024, "<I", 8),
                                           (1028, "<H", 0x0100), (1030, "<H", 0x0001)):
            with self.subTest(offset=offset):
                changed: bytearray = bytearray(candidate)
                struct.pack_into(format_code, changed, offset, value)
                with self.assertRaisesRegex(MetadataError, "certificate table"):
                    compare(original, bytes(changed))
        unaligned: bytearray = bytearray(candidate + b"x")
        struct.pack_into("<I", unaligned, 292, 17)
        struct.pack_into("<I", unaligned, 1024, 17)
        with self.assertRaisesRegex(MetadataError, "aligned trailing extent"):
            compare(original, bytes(unaligned))

    def test_direct_consumer_requires_plain_digest_strings(self) -> None:
        class DigestLabel(str):
            """Matching characters in a different runtime type."""

        original: bytes = resource_image()
        candidate: bytes = signing_layout(original)
        with self.assertRaisesRegex(MetadataError, "unsigned image SHA-256 differs"):
            compare_event_resource(original, candidate,
                                   unsigned_sha256=DigestLabel(sha256(original).hexdigest()),
                                   candidate_sha256=sha256(candidate).hexdigest())

    def test_actual_cli_uses_both_independent_pins_and_refuses_a_link(self) -> None:
        original: bytes = resource_image()
        candidate: bytes = signing_layout(original)
        with TemporaryDirectory() as directory:
            unsigned_path: Path = Path(directory) / "unsigned.dll"
            candidate_path: Path = Path(directory) / "candidate.dll"
            unsigned_path.write_bytes(original)
            candidate_path.write_bytes(candidate)
            command: list[str] = [
                sys.executable, "-I", "-B", str(ROOT / "metadata/check_signed_event_resource.py"),
                "--unsigned", str(unsigned_path), "--unsigned-sha256", sha256(original).hexdigest(),
                "--candidate", str(candidate_path), "--candidate-sha256", sha256(candidate).hexdigest(),
            ]
            passed: subprocess.CompletedProcess[str] = subprocess.run(
                command, capture_output=True, check=False, text=True, timeout=10,
            )
            self.assertEqual(passed.returncode, 0, passed.stderr)
            self.assertEqual(json.loads(passed.stdout), compare(original, candidate))
            for argument, role in ((7, "unsigned"), (11, "candidate")):
                rejected: subprocess.CompletedProcess[str] = subprocess.run(
                    [*command[:argument], "0" * 64, *command[argument + 1 :]],
                    capture_output=True, check=False, text=True, timeout=10,
                )
                self.assertEqual(rejected.returncode, 1, rejected.stderr)
                self.assertEqual(rejected.stdout, "")
                self.assertIn(f"{role} image SHA-256 differs", rejected.stderr)
            candidate_path.unlink()
            candidate_path.symlink_to(unsigned_path)
            linked: subprocess.CompletedProcess[str] = subprocess.run(
                command, capture_output=True, check=False, text=True, timeout=10,
            )
            self.assertEqual(linked.returncode, 1, linked.stderr)
            self.assertEqual(linked.stdout, "")
            self.assertIn("unreadable input", linked.stderr)
