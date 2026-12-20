"""Exercise the C132 one-edge comparison using independent Cargo-shaped JSON."""
import copy
import json
from pathlib import Path
import sys
from typing import Any
import unittest

ROOT: Path = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/chrony-comparison"))
try:
    import guarded_core
finally:
    sys.path.pop(0)


class GuardedCoreMetadata(unittest.TestCase):
    """Only the precise local development edge may distinguish the two graphs."""

    def setUp(self) -> None:
        engine: str = "path+file:///work/fixture/crates/nevrotick-engine#0.0.0"
        core: str = "path+file:///work/fixture/crates/time-core#0.0.0"
        # These authored test records deliberately include invalid JSON value
        # shapes. Dynamic values stay in the fixture, before decoder admission.
        self.original: dict[str, Any] = {
            "packages": [
                {"name": "nevrotick-engine", "version": "0.0.0", "source": None, "id": engine,
                 "dependencies": [], "targets": [{"doc": True}]},
                {"name": "time-core", "version": "0.0.0", "source": None, "id": core,
                 "dependencies": []},
            ],
            "resolve": {"nodes": [{"id": engine, "dependencies": [], "deps": [], "features": []},
                                  {"id": core, "dependencies": [], "deps": [], "features": []}]},
            "version": 1,
            "metadata": {"values": [True, 1, 2.5, {"counter": 1}], "text": 'é\\"[{}]'},
        }
        self.extended: dict[str, Any] = copy.deepcopy(self.original)
        self.extended["packages"][0]["dependencies"].append({
            "name": "time-core", "source": None, "req": "=0.0.0", "kind": "dev", "rename": None,
            "optional": False, "uses_default_features": True, "features": [], "target": None,
            "registry": None, "path": "/work/fixture/crates/time-core",
        })
        self.extended["resolve"]["nodes"][0]["dependencies"].append(core)
        self.extended["resolve"]["nodes"][0]["deps"].append({
            "name": "time_core", "pkg": core, "dep_kinds": [{"kind": "dev", "target": None}],
        })
        self.base: str = json.dumps(self.original, ensure_ascii=False)
        self.good: str = json.dumps(self.extended, ensure_ascii=False)
        guarded_core.metadata(self.base, self.good)

    def test_exact_edge_and_restoration_are_admitted(self) -> None:
        guarded_core.metadata(self.base, json.dumps(self.extended, sort_keys=True, indent=2))
        with self.assertRaisesRegex(ValueError, "metadata dev edge"):
            guarded_core.metadata(self.base, self.base)
        guarded_core.metadata(self.base, self.good)

    def test_added_edge_rejects_integer_booleans_and_other_changes(self) -> None:
        for key, value in (("optional", 0), ("uses_default_features", 1), ("kind", "normal"),
                           ("path", "/other/time-core")):
            with self.subTest(key=key, value=value):
                candidate: dict[str, Any] = copy.deepcopy(self.extended)
                candidate["packages"][0]["dependencies"][0][key] = value
                with self.assertRaisesRegex(ValueError, "metadata dev edge"):
                    guarded_core.metadata(self.base, json.dumps(candidate))
        candidate = copy.deepcopy(self.extended)
        candidate["resolve"]["nodes"][0]["deps"][0]["dep_kinds"][0]["kind"] = None
        with self.assertRaisesRegex(ValueError, "composition resolved edge"):
            guarded_core.metadata(self.base, json.dumps(candidate))
        guarded_core.metadata(self.base, self.good)

    def test_unchanged_fields_require_exact_recursive_types_and_values(self) -> None:
        for before, after in (("\"version\": 1", "\"version\": true"),
                              ("\"counter\": 1", "\"counter\": 1.0"),
                              ("\"doc\": true", "\"doc\": 1"),
                              ("[true, 1, 2.5,", "[1, true, 2.5,"),
                              ("2.5", "2.50000000000000000001"),
                              ("2.5", "2.6")):
            with self.subTest(before=before, after=after):
                candidate: str = self.good.replace(before, after, 1)
                self.assertNotEqual(candidate, self.good)
                with self.assertRaisesRegex(ValueError, "metadata other change"):
                    guarded_core.metadata(self.base, candidate)
        guarded_core.metadata(self.base, self.good)

    def test_duplicate_fields_and_malformed_documents_refuse_in_either_input(self) -> None:
        for raw in (self.base, self.good):
            for before, after in (("\"version\": 1", "\"version\": 1, \"version\": 1"),
                                  ("\"counter\": 1", r'"\u0063ounter": 1, "counter": 1')):
                candidate: str = raw.replace(before, after, 1)
                with self.subTest(before=before, after=after), self.assertRaises(ValueError):
                    self.assertNotEqual(candidate, raw)
                    if raw == self.base:
                        guarded_core.metadata(candidate, self.good)
                    else:
                        guarded_core.metadata(self.base, candidate)
            for candidate in (raw + " {}", raw[:-1], "[]", "null"):
                with self.subTest(prefix=candidate[:20]), self.assertRaises(ValueError):
                    if raw == self.base:
                        guarded_core.metadata(candidate, self.good)
                    else:
                        guarded_core.metadata(self.base, candidate)
        duplicate_edge: str = self.good.replace('"optional": false', '"optional": false, "optional": false', 1)
        with self.assertRaises(ValueError):
            guarded_core.metadata(self.base, duplicate_edge)
        guarded_core.metadata(self.base, self.good)

    def test_nonfinite_and_oversize_numbers_refuse_before_graph_comparison(self) -> None:
        maximum: str = "1" * 128
        guarded_core.metadata(self.base.replace("2.5", maximum, 1), self.good.replace("2.5", maximum, 1))
        for number in ("NaN", "Infinity", "-Infinity", "1e9999", "1" * 129):
            original: str = self.base.replace("2.5", number, 1)
            extended: str = self.good.replace("2.5", number, 1)
            self.assertNotEqual(original, self.base)
            self.assertNotEqual(extended, self.good)
            # Equal malformed numbers must be refused by decoding even when the
            # rest of the graphs agree after the development edge is removed.
            reports: tuple[tuple[str, str, str], ...] = (
                ("original", original, self.good),
                ("extended", self.base, extended),
                ("both", original, extended),
            )
            for side, base, candidate in reports:
                with self.subTest(number=number, side=side), self.assertRaisesRegex(
                        ValueError, "^guarded composition invalid metadata JSON$"):
                    guarded_core.metadata(base, candidate)
        guarded_core.metadata(self.base, self.good)

    def test_wrong_graph_shape_refuses(self) -> None:
        for key, value in (("packages", {}), ("packages", [True]), ("resolve", []), ("resolve", {"nodes": [None]})):
            candidate: dict[str, Any] = copy.deepcopy(self.extended)
            candidate[key] = value
            with self.subTest(key=key, value=value), self.assertRaises(ValueError):
                guarded_core.metadata(self.base, json.dumps(candidate))
        for key, value in (("id", True), ("id", []), ("dependencies", {}),
                           ("dependencies", [None])):
            candidate = copy.deepcopy(self.extended)
            candidate["packages"][0][key] = value
            with self.subTest(package_field=key, value=value), self.assertRaises(ValueError):
                guarded_core.metadata(self.base, json.dumps(candidate))
        for key, value in (("dependencies", {}), ("dependencies", [0]),
                           ("deps", {"pkg": "time-core"}), ("deps", [True])):
            candidate = copy.deepcopy(self.extended)
            candidate["resolve"]["nodes"][0][key] = value
            with self.subTest(resolve_field=key, value=value), self.assertRaisesRegex(
                    ValueError, "metadata graph shape"):
                guarded_core.metadata(self.base, json.dumps(candidate))
        # Two equally malformed owner records cannot become admitted merely
        # because the remainder agrees after the development edge is removed.
        base: dict[str, Any] = copy.deepcopy(self.original)
        candidate = copy.deepcopy(self.extended)
        for report in (base, candidate):
            report["packages"][0]["id"] = True
            report["resolve"]["nodes"][0]["id"] = True
        with self.assertRaisesRegex(ValueError, "metadata owners"):
            guarded_core.metadata(json.dumps(base), json.dumps(candidate))
        guarded_core.metadata(self.base, self.good)

    def test_metadata_byte_and_nesting_boundaries(self) -> None:
        maximum: int = 8 * 1024 * 1024
        padded: str = self.good + " " * (maximum - len(self.good.encode("utf-8")))
        self.assertEqual(len(padded.encode("utf-8")), maximum)
        guarded_core.metadata(self.base, padded)
        with self.assertRaisesRegex(ValueError, "metadata size"):
            guarded_core.metadata(self.base, padded + " ")
        # The top-level object is depth one; the nested extension is exactly depth 64.
        for depth in (63, 64):
            nested: str = '"extra":' + "[" * depth + "null" + "]" * depth + ","
            base: str = "{" + nested + self.base[1:]
            extended: str = "{" + nested + self.good[1:]
            if depth == 63:
                guarded_core.metadata(base, extended)
            else:
                with self.assertRaisesRegex(ValueError, "metadata depth"):
                    guarded_core.metadata(base, extended)
        guarded_core.metadata(self.base, self.good)
