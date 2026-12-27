"""Source delivery contracts are checked independently of production encoders."""

from __future__ import annotations

import contextlib
import importlib
import dataclasses
import hashlib
import io
import json
import shutil
import sys
import unittest
from unittest import mock
import xml.etree.ElementTree as ET

from fixture_edits import inject_bytes, inject_source, require_selector
from test_pipeline import REPOSITORY, LITERAL_SENTINEL, SourceFixture, json_data, snapshot


class ProducerDeliveryCliTests(SourceFixture):
    def copy_pipeline(self) -> None:
        """Use the real isolated CLI with an owned changed-producer fixture."""
        for relative in ("metadata/__init__.py",):
            destination = self.root / relative
            destination.write_bytes((REPOSITORY / relative).read_bytes())
        shutil.copytree(REPOSITORY / "metadata/pipeline", self.root / "metadata/pipeline")
        self.entrypoint = self.root / "metadata/pipeline/__main__.py"

    def test_direct_msix_source_generation_and_check(self) -> None:
        self.generate()
        self.require_success(self.cli("check", output=self.output))
        name = "authoring/msix-inputs.json"
        status = json_data(self.output / name)
        self.assertEqual((status["schema_version"], status.get("distribution_route")), (3, "direct-msix"))
        self.assertIs(status["complete_manifest"], False)
        self.assertIsNone(status["identity"])
        self.assertEqual(status["ui_activation"], {
            "role": "ui", "executable": "nevrotick-ui.exe", "application_id": None,
            "runtime_behavior": "packagedClassicApp", "trust_level": "mediumIL",
            "visual_elements": {
                "Square44x44Logo": "Assets/Square44x44Logo.png",
                "Square150x150Logo": "Assets/Square150x150Logo.png",
            },
        })
        logos = {row["key"]: (row["value"], row["status"]) for row in status["fields"]}
        self.assertEqual(logos["catalogue.B.6.2.Package/Properties/Logo"],
                         ("Assets/PackageLogo.png", "derived"))
        self.assertEqual(logos["catalogue.B.6.5.uap:VisualElements/@Square44x44Logo"],
                         ("Assets/Square44x44Logo.png", "populated"))
        self.assertEqual(logos["catalogue.B.6.5.uap:VisualElements/@Square150x150Logo"],
                         ("Assets/Square150x150Logo.png", "populated"))
        pending = {row["path"]: row["reason"] for row in status["pending"]}
        self.assertIn("Name and Publisher", pending["package.identity"])
        self.assertIn("services.identities", pending)
        self.assertFalse((self.output / "authoring/store.csv").exists())
        legacy = self.output / "authoring/store.csv"
        legacy.write_text("field,value,status\n")
        self.require_rejection(self.cli("check", output=self.output))
        self.assertEqual(legacy.read_text(), "field,value,status\n")
        self.require_rejection(self.cli("validate", "--stage", "release"))

    def test_direct_msix_source_generation_and_check_with_pending_logos(self) -> None:
        logos = ("Square44x44Logo", "Square150x150Logo")
        for pending in ((logos[0],), (logos[1],), logos):
            with self.subTest(pending=pending):
                self.write_record(self.original_record)
                for logo in pending:
                    key = f'"catalogue.B.6.5.uap:VisualElements/@{logo}"'
                    self.replace_once(
                        next(line for line in self.original_record.splitlines() if line.startswith(key + " = ")),
                        key + ' = { value = "", status = "pending", source = "catalogue:B.6.5", '
                        'reason = "Await reviewed artwork." }',
                    )
                report = self.require_success(self.cli("validate", "--stage", "source"))
                self.assertEqual(report["status"], "valid-source")
                output = self.base / "-".join(pending)
                self.require_success(self.cli("generate", output=output))
                self.require_success(self.cli("check", output=output))
                record = json_data(output / "authoring/msix-inputs.json")
                expected = {logo: "" if logo in pending else f"Assets/{logo}.png" for logo in logos}
                self.assertEqual(record["ui_activation"]["visual_elements"], expected)
                fields = {row["key"]: (row["value"], row["status"]) for row in record["fields"]}
                for logo, value in expected.items():
                    self.assertEqual(fields["catalogue.B.6.5.uap:VisualElements/@" + logo],
                                     (value, "pending" if logo in pending else "populated"))

    def test_direct_msix_artwork_refuses_unsafe_relative_paths(self) -> None:
        for path in ("PackageLogo.png", "Square44x44Logo.png", "Square150x150Logo.png"):
            with self.subTest(path=path):
                self.write_record(self.original_record)
                self.replace_once(f'"Assets/{path}"', f'"Assets/../{path}"')
                self.require_rejection(self.cli("generate", output=self.output))
                self.assertFalse(self.output.exists())

    def test_inspect_msix_binds_inputs_and_reports_only_incomplete_preparation(self) -> None:
        """A legitimate owned generation supplies hashes and four unadmitted product roles."""
        self.generate()
        original_entries = set(self.base.rglob("*"))
        original_bytes = snapshot(self.base)
        report = self.require_success(self.cli("inspect-msix", output=self.output))
        pending = report.pop("pending")
        self.assertIsInstance(pending, list)
        self.assertEqual(len(pending), 6)
        for item in pending:
            self.assertEqual(set(item), {"path", "owner", "required_stage"})
        self.assertEqual(
            {(item["path"], item["owner"], item["required_stage"]) for item in pending},
            {
                ("release.version", "W11-W10/P6", "release"),
                ("package.identity", "W11-W10/P6", "release"),
                ("services.identities", "W11-W05", "release"),
                ("diagnostics.provider", "W11-W08", "release"),
                ("public.destinations", "W11-W10/P6", "release"),
                ("release.qualification", "W11-W10/P6", "release"),
            },
        )
        self.assertIs(report["assembly_ready"], False)
        self.assertEqual(
            report,
            {
                "schema_version": 1,
                "status": "assembly-inputs-incomplete",
                "distribution_route": "direct-msix",
                "package_identity": None,
                "assembly_ready": False,
                "generation_receipt_sha256": hashlib.sha256(original_bytes["generated/receipt.json"]).hexdigest(),
                "authoring_inputs": {
                    path: hashlib.sha256(original_bytes["generated/" + path]).hexdigest()
                    for path in (
                        "authoring/msix-inputs.json",
                        "authoring/service-inputs.json",
                        "authoring/event-inputs.json",
                    )
                },
                "roles": {
                    "ui": {"source_state": "fixture", "artifact_status": "not-admitted"},
                    "engine": {"source_state": "planned", "artifact_status": "not-admitted"},
                    "broker": {"source_state": "planned", "artifact_status": "not-admitted"},
                    "helper": {"source_state": "planned", "artifact_status": "not-admitted"},
                },
            },
        )
        self.require_rejection(self.cli("inspect-msix", "--stage", "release", output=self.output))
        self.assertEqual(snapshot(self.base), original_bytes)
        self.assertEqual(set(self.base.rglob("*")), original_entries)

    def test_inspect_msix_refuses_self_consistent_forged_identity(self) -> None:
        """Agreeing descriptor and receipt bytes cannot fill the unresolved identity."""
        self.generate()
        selected = self.output / "authoring/msix-inputs.json"
        receipt = self.output / "receipt.json"
        original_descriptor = selected.read_bytes()
        original_receipt = receipt.read_bytes()
        descriptor = json.loads(original_descriptor)
        descriptor["identity"] = {"Name": "Fixture.Unapproved", "Publisher": "CN=Fixture"}
        descriptor["complete_manifest"] = True
        forged = (json.dumps(descriptor, ensure_ascii=False, indent=2, sort_keys=True) + "\n").encode()
        forged_receipt = json.loads(original_receipt)
        rows = [row for row in forged_receipt["files"] if row["path"] == "authoring/msix-inputs.json"]
        self.assertEqual(len(rows), 1)
        row = rows[0]
        self.assertEqual(row["sha256"], hashlib.sha256(original_descriptor).hexdigest())
        row.update(bytes=len(forged), sha256=hashlib.sha256(forged).hexdigest())
        selected.write_bytes(forged)
        receipt.write_text(json.dumps(forged_receipt, ensure_ascii=False, indent=2, sort_keys=True) + "\n")
        forged_snapshot = snapshot(self.base)
        self.require_rejection(self.cli("inspect-msix", output=self.output))
        self.assertEqual(snapshot(self.base), forged_snapshot)
        selected.write_bytes(original_descriptor)
        receipt.write_bytes(original_receipt)
        self.require_success(self.cli("inspect-msix", output=self.output))

    def test_inspect_msix_keeps_admitted_bytes_after_named_leaf_changes(self) -> None:
        """Report identity is determined by the admitted snapshot rather than a later path read."""
        self.generate()
        healthy = self.require_success(self.cli("inspect-msix", output=self.output))
        sys.path.insert(0, str(REPOSITORY))
        try:
            generator = importlib.import_module("metadata.pipeline.generate")
            cli = importlib.import_module("metadata.pipeline.__main__")
        finally:
            sys.path.remove(str(REPOSITORY))
        admit = generator._read_checked_generation
        leaf = self.output / "authoring/msix-inputs.json"
        changed = b'{"PRIVATE-REJECTED-CONTENT-934781": true}'
        stdout, stderr = io.StringIO(), io.StringIO()

        def replace_after_admission(*args, **kwargs):
            admitted = admit(*args, **kwargs)
            leaf.write_bytes(changed)
            return admitted

        with mock.patch.object(generator, "_read_checked_generation", side_effect=replace_after_admission) as read:
            with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
                status = cli.main(["inspect-msix", "--root", str(self.root), "--output", str(self.output)])
        read.assert_called_once()
        self.assertEqual(leaf.read_bytes(), changed)
        self.assertEqual(status, 0, stderr.getvalue())
        self.assertEqual(stderr.getvalue(), "")
        self.assertEqual(json.loads(stdout.getvalue()), healthy)
        self.require_rejection(self.cli("inspect-msix", output=self.output))

    def test_inspect_msix_refuses_same_byte_alias(self) -> None:
        """A relevant generated leaf must retain single-file custody even with the right hash."""
        self.generate()
        path = self.output / "authoring/service-inputs.json"
        alias = self.base / "same-service-bytes"
        alias.hardlink_to(path)
        comparison = snapshot(self.base)
        self.assertEqual(comparison["same-service-bytes"], comparison["generated/authoring/service-inputs.json"])
        self.require_rejection(self.cli("inspect-msix", output=self.output))
        self.assertEqual(snapshot(self.base), comparison)
        self.assertTrue(alias.samefile(path))
        alias.unlink()
        self.require_success(self.cli("inspect-msix", output=self.output))

    def test_inspect_msix_binds_optional_event_compiler_input(self) -> None:
        """The compilation input is an additional authoring hash when the owner supplies it."""
        self.replace_once("[fields]", (
            '[diagnostics.event_provider]\n'
            'name = "NevroTick-TestService"\n'
            'guid = "407b0d7f-0220-4ca1-9e6b-d0a6c0d33380"\n'
            'package_resource_file = "nevrotick-test-events.dll"\n\n'
            '[fields]'
        ))
        self.generate()
        report = self.require_success(self.cli("inspect-msix", output=self.output))
        expected_paths = {
            "authoring/msix-inputs.json",
            "authoring/service-inputs.json",
            "authoring/event-inputs.json",
            "authoring/service-events.man",
        }
        self.assertEqual(
            report["authoring_inputs"],
            {path: hashlib.sha256((self.output / path).read_bytes()).hexdigest() for path in expected_paths},
        )
        self.assertIs(report["assembly_ready"], False)

    def test_wrong_msix_route_is_refused_before_publication(self) -> None:
        self.copy_pipeline()
        self.generate()
        producer = self.root / "metadata/pipeline/generate.py"
        original: str = producer.read_text()
        selected: str = '"distribution_route": "direct-msix", "complete_manifest": False,'
        producer.write_text(inject_source(
            original, selected, selected.replace("direct-msix", "microsoft-store"),
            owner="build_outputs", statement='outputs["authoring/msix-inputs.json"] = '))
        invalid = self.base / "invalid-route"
        self.require_rejection(self.cli("generate", output=invalid))
        self.assertFalse(invalid.exists())

    def test_wrong_producer_mapping_is_refused_before_publication(self) -> None:
        self.copy_pipeline()
        self.require_success(self.cli("generate", output=self.output))
        producer = self.root / "metadata/pipeline/generate.py"
        text = producer.read_text()
        old = '("PUBLISHER", model.product.publisher)'
        producer.write_text(inject_source(text, old, '("PUBLISHER", model.product.name)',
                                          owner="build_outputs", statement="shared_constants = "))
        invalid = self.base / "invalid"
        self.require_rejection(self.cli("generate", output=invalid))
        self.assertFalse(invalid.exists())

    def test_xml_encoding_defect_is_refused_before_publication(self) -> None:
        self.copy_pipeline()
        self.require_success(self.cli("generate", output=self.output))
        # The independent consumer receives bytes, including their declaration.
        healthy = (self.output / "authoring/display.xml").read_bytes()
        self.assertEqual(ET.fromstring(healthy).tag,
                         "{urn:nevrotick:metadata:authoring:1}metadata")
        producer = self.root / "metadata/pipeline/generate.py"
        text = producer.read_text()
        old = 'rendered: bytes = ET.tostring(root, encoding="utf-8", xml_declaration=True)'
        # Introduce the contradictory declaration directly. No second text
        # replacement in the child can silently leave the encoding unchanged.
        changed: str = ('rendered: bytes = b"<?xml version=\'1.0\' encoding=\'utf-16\'?>\\n" + '
                        'ET.tostring(root, encoding="utf-8", xml_declaration=False)')
        producer.write_text(inject_source(text, old, changed, owner="_display_xml"))
        invalid = self.base / "invalid-xml"
        self.require_rejection(self.cli("generate", output=invalid))
        self.assertFalse(invalid.exists())

    def test_wrong_event_mapping_is_refused_before_publication(self) -> None:
        self.copy_pipeline()
        self.replace_once("[fields]", (
            '[diagnostics.event_provider]\n'
            'name = "NevroTick-TestService"\n'
            'guid = "407b0d7f-0220-4ca1-9e6b-d0a6c0d33380"\n'
            'package_resource_file = "nevrotick-test-events.dll"\n\n'
            '[fields]'
        ))
        self.generate()
        producer = self.root / "metadata/pipeline/generate.py"
        original = producer.read_text()
        faults = (
            ('value="2" version="1"', 'value="3" version="1"'),
            ('name="Sequence" inType="win:UInt64"', 'name="Sequence" inType="win:UInt32"'),
            ('<provider name="{provider.name}"', '<provider name="NevroTick-OtherService"'),
            ('guid="{{{provider.guid}}}"', 'guid="{{1ed10840-1c77-44c4-91b4-e796f8729064}}"'),
            ('name="{provider.name}/Operational"', 'name="{provider.name}/Other"'),
            ('level="win:Error"\n              channel="ServiceOperational"',
             'level="win:Error"\n              channel="Unrelated"'),
            ('enabled="false"', 'enabled="true"'),
            ('resourceFileName="{provider.package_resource_file}"', 'resourceFileName="nevrotick-other-events.dll"'),
            (' messageFileName="{provider.package_resource_file}"', ''),
            ('messageFileName="{provider.package_resource_file}"', 'messageFileName="C:/Windows/nevrotick-test-events.dll"'),
            ('xmlns:win="http://manifests.microsoft.com/win/2004/08/windows/events"',
             'xmlns:win="urn:wrong"'),
            ('<templates>', '<templates xmlns:win="urn:wrong">'),
            ('<events>\n      <provider', '<events>&#160;\n      <provider'),
        )
        for old, new in faults:
            with self.subTest(old=old):
                producer.write_text(inject_source(original, old, new, owner="_service_events",
                                                  statement='return f"""'))
                untouched = self.base / "invalid-manifest"
                self.require_rejection(self.cli("generate", output=untouched))
                self.assertFalse(untouched.exists())

    def test_description_edit_reaches_required_views_and_old_tree_stays_stale(self) -> None:
        self.require_success(self.cli("generate", output=self.output))
        old = json_data(self.output / "metadata.json")["product"]["description"]
        new = LITERAL_SENTINEL + "\nSecond source line"
        self.replace_once('description = ' + json.dumps(old),
                          'description = ' + json.dumps(new, ensure_ascii=False))
        fresh = self.base / "fresh"
        self.require_success(self.cli("generate", output=fresh))
        self.require_success(self.cli("check", output=fresh))
        self.require_rejection(self.cli("check", output=self.output))
        self.assertEqual(json_data(self.output / "metadata.json")["product"]["description"], old)
        self.assertEqual(json_data(fresh / "metadata.json")["product"]["description"], new)
        # Inspect literals and records independently of the delivery checker.
        from test_pipeline import rust_string
        import xml.etree.ElementTree as ET
        self.assertEqual(rust_string((fresh / "rust/product.rs").read_text(), "PRODUCT_DESCRIPTION"), new)
        xml = ET.fromstring((fresh / "authoring/display.xml").read_bytes())
        self.assertEqual(xml.find("{*}product/{*}description").text, new)
        self.assertEqual(json_data(fresh / "authoring/msix-inputs.json")["description"], new)


class DeliveryObservationTests(SourceFixture):
    @classmethod
    def setUpClass(cls) -> None:
        sys.path.insert(0, str(REPOSITORY))
        try:
            cls.contract = importlib.import_module("metadata.pipeline.contract")
            cls.generator = importlib.import_module("metadata.pipeline.generate")
            cls.delivery = importlib.import_module("metadata.pipeline.delivery")
        finally:
            sys.path.remove(str(REPOSITORY))

    def setUp(self) -> None:
        super().setUp()
        self.model = self.contract.load_metadata(self.root)
        self.outputs = self.generator.build_outputs(self.model)

    def reject(self, outputs: object) -> None:
        with self.assertRaises(self.contract.MetadataError):
            self.delivery.verify_delivery(self.model, outputs)

    def test_direct_event_provider_model_cannot_bypass_admission(self) -> None:
        provider = self.contract.EventProvider(
            "NevroTick-TestService", "407b0d7f-0220-4ca1-9e6b-d0a6c0d33380", "nevrotick-test-events.dll",
        )
        model = dataclasses.replace(self.model, event_provider=provider)
        outputs = self.generator.build_outputs(model)
        self.delivery.verify_delivery(model, outputs)
        for forged in (dataclasses.replace(provider, package_resource_file="../foreign.dll"),
                       object.__new__(self.contract.EventProvider)):
            with self.subTest(provider_type=type(forged)):
                invalid = dataclasses.replace(model, event_provider=forged)
                with self.assertRaisesRegex(self.contract.MetadataError, "diagnostics.event_provider"):
                    self.generator.build_outputs(invalid)

    def json_change(self, name: str, change) -> dict[str, bytes]:
        outputs = self.outputs.copy()
        value = json.loads(outputs[name])
        change(value)
        outputs[name] = json.dumps(value, ensure_ascii=False).encode()
        return outputs

    def test_source_contract_reports_reached_artifacts_and_future_gaps(self) -> None:
        self.delivery.verify_delivery(self.model, self.outputs)
        report = json.loads(self.outputs["field-coverage.json"])["delivery"]
        self.assertEqual(report, self.delivery.delivery_contract(self.model))
        self.assertEqual(report["scope"], "generated-source")
        self.assertEqual(report["obligation_count"], len(report["obligations"]))
        self.assertEqual({row["artifact"] for row in report["artifact_contracts"]}, set(self.outputs))
        self.assertEqual(set(report["public_artifacts"]) & set(report["internal_only_artifacts"]), set())
        self.assertFalse(report["release_qualified"])
        for key in ("compiled_artifact_readback", "native_installed_readback", "package_privacy_readback"):
            self.assertEqual(report[key], "not-run")
        self.assertTrue(any(row["source"] == "platform.cpu_floor" for row in report["obligations"]))
        self.assertTrue(any(row["component"] == "ui" and row["artifact"] == "rc/ui.rc"
                            for row in report["obligations"]))
        self.assertTrue(all("value" not in row for row in report["obligations"]))

    def test_critical_report_bindings_have_independent_meaning(self) -> None:
        report = json.loads(self.outputs["field-coverage.json"])["delivery"]
        bindings = {
            (row["source"], row["component"], row["artifact"],
             row["locator"], row["representation"])
            for row in report["obligations"]
        }
        # Literal requirements for the current fixture/observer roles, rather
        # than values or expectations returned by delivery_contract().
        required = {
            ("product.publisher", "product", "metadata.json", "/product/publisher", "identity"),
            ("product.publisher", "ui", "rc/ui.rc", "CompanyName", "identity"),
            ("product.name", "observe", "rc/observe.rc", "ProductName", "identity"),
            ("platform.target", "product", "rust/product.rs", "TARGET", "identity"),
            ("platform.cpu_floor", "product", "metadata.json", "/cpu_floor", "identity"),
            ("component.ui.license", "ui", "rust/ui.rs", "LICENSE", "identity"),
            ("component.observe.license", "observe", "rust/observe.rs", "LICENSE", "identity"),
            ("component.ui.file_version", "ui", "rc/ui.rc", "FILEVERSION", "identity"),
            ("component.observe.version", "observe", "rc/observe.rc", "FileVersion", "identity"),
            ("component.ui.binary_name", "ui", "rust/ui.rs", "ORIGINAL_FILENAME",
             "append-.exe-if-absent"),
            ("component.ui.binary_name", "ui", "rc/ui.rc", "OriginalFilename",
             "append-.exe-if-absent"),
            ("component.ui.display_name", "ui", "authoring/display.xml",
             "/metadata/components/ui/name", "identity"),
            ("component.broker.scm.name", "broker", "authoring/service-inputs.json",
             "/services/broker/technical_name", "resolved-value-or-null"),
        }
        self.assertLessEqual(required, bindings)
        self.assertEqual(len(bindings), len(report["obligations"]))
        self.assertEqual(set(report["public_artifacts"]), {
            "metadata.json", "rust/product.rs", "rust/ui.rs", "rust/observe.rs",
            "rc/ui.rc", "rc/observe.rc",
        })
        self.assertEqual(set(report["internal_only_artifacts"]), {
            "field-register.json", "field-coverage.json", "authoring/display.xml",
            "authoring/msix-inputs.json", "authoring/service-inputs.json",
            "authoring/event-inputs.json", "authoring/project-inputs.json",
        })
        self.assertFalse(any(row["artifact"].startswith(("rust/engine", "rc/engine",
                                                       "rust/broker", "rc/broker",
                                                       "rust/helper", "rc/helper"))
                             for row in report["obligations"]))

    def test_agreeing_projections_cannot_replace_source_truth(self) -> None:
        outputs = self.json_change("metadata.json", lambda data: data["product"].__setitem__("publisher", "Wrong"))
        # Both the publisher and derived author have this value. Change
        # each named declaration once, keeping the other projections aligned.
        for constant in (b"PUBLISHER", b"AUTHOR_NAME"):
            declaration: bytes = b"pub const " + constant + b": &str = "
            outputs["rust/product.rs"] = inject_bytes(
                outputs["rust/product.rs"], declaration + b'"David Osipov"', declaration + b'"Wrong"')
        for name in ("rc/ui.rc", "rc/observe.rc"):
            outputs[name] = inject_bytes(outputs[name], b'"David Osipov\\0"', b'"Wrong\\0"')
        self.reject(outputs)

    def test_same_count_component_and_license_swaps_are_refused(self) -> None:
        outputs = self.outputs.copy()
        outputs["rust/ui.rs"], outputs["rust/observe.rs"] = outputs["rust/observe.rs"], outputs["rust/ui.rs"]
        self.reject(outputs)
        outputs = self.outputs.copy()
        outputs["rust/ui.rs"] = inject_bytes(outputs["rust/ui.rs"], b'"GPL-3.0-only"', b'"GPL-2.0-only"')
        self.reject(outputs)

    def test_public_json_rejects_private_or_extra_fields(self) -> None:
        for name in ("metadata.json",):
            with self.subTest(name=name):
                self.reject(self.json_change(name, lambda data: data["public_metadata"].__setitem__(
                    "project.author.email", "PRIVATE-EMAIL@example.test")))

    def test_duplicate_json_keys_and_boolean_integer_confusion_are_refused(self) -> None:
        outputs = self.outputs.copy()
        outputs["metadata.json"] = b'{"schema_version":1,' + outputs["metadata.json"][1:]
        self.reject(outputs)
        self.reject(self.json_change("metadata.json", lambda data: data.__setitem__("schema_version", True)))

    def test_nonfinite_json_constants_are_refused_by_the_delivery_reader(self) -> None:
        name: str = "metadata.json"
        valid_outputs: dict[str, bytes] = self.outputs.copy()
        schema_version: bytes = b'"schema_version": 1,'
        require_selector(valid_outputs[name].count(schema_version))

        constant: bytes
        for constant in (b"NaN", b"Infinity", b"-Infinity"):
            with self.subTest(constant=constant):
                altered: bytes = valid_outputs[name].replace(
                    schema_version, b'"schema_version": ' + constant + b",", 1
                )
                expected: dict[str, bytes] = {**valid_outputs, name: altered}
                supplied: dict[str, bytes] = expected.copy()
                with self.assertRaises(self.contract.MetadataError) as refused:
                    self.delivery.verify_delivery(self.model, supplied)
                self.assertEqual(str(refused.exception), "delivery-invalid-source-projection")
                cause: BaseException | None = refused.exception.__cause__
                self.assertIs(type(cause), self.contract.MetadataError)
                self.assertEqual(str(cause), "delivery-nonfinite-json")
                self.assertEqual(supplied, expected)

        self.delivery.verify_delivery(self.model, self.outputs)
        self.assertEqual(self.outputs, valid_outputs)

    def test_internal_register_omissions_and_duplicate_rows_are_refused(self) -> None:
        self.reject(self.json_change("field-register.json", lambda data: data["fields"].pop()))
        self.reject(self.json_change("authoring/project-inputs.json", lambda data: data["fields"].__setitem__(
            0, data["fields"][1])))

    def test_rust_and_resource_comments_cannot_publish_private_values(self) -> None:
        for name in ("rust/product.rs", "rc/ui.rc"):
            with self.subTest(name=name):
                outputs = self.outputs.copy()
                outputs[name] += b"// PRIVATE-EMAIL@example.test\n"
                self.reject(outputs)

    def test_rust_and_resource_unknown_statements_are_refused(self) -> None:
        for name, source in (("rust/ui.rs", b'include!("other.rs");\n'),
                             ("rc/ui.rc", b'#include "other.rc"\n')):
            with self.subTest(name=name):
                outputs = self.outputs.copy()
                outputs[name] += source
                self.reject(outputs)

    def test_duplicate_rust_constants_and_resource_values_are_refused(self) -> None:
        for name, marker in (("rust/product.rs", 'pub const PRODUCT_NAME:'),
                             ("rc/ui.rc", 'VALUE "ProductName",')):
            outputs = self.outputs.copy()
            text = outputs[name].decode()
            line = next(line for line in text.splitlines() if marker in line)
            if name.endswith(".rs"):
                line = "/// Reviewed metadata projection for `PRODUCT_NAME`.\n" + line
            outputs[name] = (text + line + "\n").encode()
            self.reject(outputs)

    def test_xml_unclaimed_text_entities_comments_and_extra_components_are_refused(self) -> None:
        original: bytes = self.outputs["authoring/display.xml"]
        changes: list[bytes] = [
            inject_bytes(original, b"<product>", b"<product>PRIVATE"),
            inject_bytes(original, b"</product>", b"</product>PRIVATE"),
            inject_bytes(original, b"<product>", b"<!-- PRIVATE --><product>"),
            inject_bytes(original, b"<product>", b"<?unexpected PRIVATE?><product>"),
            inject_bytes(original, b"<product>", b'<!DOCTYPE metadata [<!ENTITY x "PRIVATE">]><product>'),
            inject_bytes(original, b'id="ui"', b'id="observe"'),
        ]
        for changed in changes:
            with self.subTest(change=changed[:100]):
                outputs = self.outputs.copy(); outputs["authoring/display.xml"] = changed
                self.reject(outputs)

    def test_xml_encoding_declaration_matches_the_actual_byte_contract(self) -> None:
        name = "authoring/display.xml"
        original = self.outputs[name]
        self.assertEqual(ET.fromstring(original).tag,
                         "{urn:nevrotick:metadata:authoring:1}metadata")
        for encoding in (b"utf-16", b"iso-8859-1", b"unknown-private-charset"):
            with self.subTest(encoding=encoding):
                changed: bytes = inject_bytes(original, b"encoding='utf-8'", b"encoding='" + encoding + b"'")
                self.reject({**self.outputs, name: changed})

    def test_xml_generated_utf8_declaration_neighbors_remain_readable(self) -> None:
        name = "authoring/display.xml"
        original = self.outputs[name]
        for changed in (
            inject_bytes(original, b"encoding='utf-8'", b"encoding='UTF-8'"),
            inject_bytes(original, b"version='1.0' encoding='utf-8'", b'version="1.0" encoding="UTF-8"'),
            inject_bytes(original, b"?>\n", b"?>\r\n"),
        ):
            with self.subTest(prefix=changed[:80]):
                self.assertEqual(ET.fromstring(changed).tag,
                                 "{urn:nevrotick:metadata:authoring:1}metadata")
                self.delivery.verify_delivery(self.model, {**self.outputs, name: changed})

    def test_xml_requires_the_declared_generated_utf8_source_form(self) -> None:
        name = "authoring/display.xml"
        original = self.outputs[name]
        declaration: bytes = original.partition(b"?>\n")[0] + b"?>\n"
        for changed in (b"\xef\xbb\xbf" + original, inject_bytes(original, declaration, b""),
                        inject_bytes(original, b"version='1.0'", b"version='1.1'"),
                        inject_bytes(original, b"<product>", b"<product>\xff")):
            with self.subTest(prefix=changed[:80]):
                self.reject({**self.outputs, name: changed})

    def test_direct_msix_receiver_refuses_store_artifact_and_wrong_route(self) -> None:
        name = "authoring/msix-inputs.json"
        self.delivery.verify_delivery(self.model, self.outputs)
        self.reject({**self.outputs, "authoring/store.csv": b"field,value,status\n"})
        for field, value in (
            ("distribution_route", "microsoft-store"),
            ("schema_version", 1),
            ("complete_manifest", True),
            ("identity", {"Name": "Fixture.Package", "Publisher": "CN=Fixture"}),
        ):
            with self.subTest(field=field):
                self.reject(self.json_change(name, lambda data: data.__setitem__(field, value)))

    def test_direct_msix_receiver_refuses_conflicting_ui_activation(self) -> None:
        name = "authoring/msix-inputs.json"
        self.delivery.verify_delivery(self.model, self.outputs)
        for field, value in (
            ("role", "observer"),
            ("executable", "nevrotick-observe.exe"),
            ("application_id", "Invented.App"),
            ("trust_level", "appContainer"),
            ("runtime_behavior", "win32App"),
            ("EntryPoint", "Windows.FullTrustApplication"),
            ("visual_elements", {
                "Square44x44Logo": "Assets/Square150x150Logo.png",
                "Square150x150Logo": "Assets/Square44x44Logo.png",
            }),
        ):
            with self.subTest(field=field):
                self.reject(self.json_change(name, lambda data: data["ui_activation"].__setitem__(field, value)))

    def test_direct_observer_requires_exact_plain_types_paths_and_budgets(self) -> None:
        self.reject({})
        self.reject({**self.outputs, "extra.json": b"{}"})
        self.reject({**self.outputs, "metadata.json": bytearray(self.outputs["metadata.json"])})
        self.reject({**self.outputs, "metadata.json": b" " * (1024 * 1024 + 1)})
        class ForeignDict(dict):
            pass
        self.reject(ForeignDict(self.outputs))

    def test_direct_observer_and_report_cannot_bypass_model_contract(self) -> None:
        model = dataclasses.replace(self.model, cpu_floor="native")
        with self.assertRaises(self.contract.MetadataError):
            self.delivery.delivery_contract(model)
        with self.assertRaises(self.contract.MetadataError):
            self.delivery.verify_delivery(model, self.outputs)

    def test_read_only_check_independently_rechecks_actual_payloads(self) -> None:
        self.generate()
        with mock.patch.object(self.generator, "verify_delivery", wraps=self.delivery.verify_delivery) as observe:
            self.generator.check(self.root, self.output)
        # Once during expected generation, again for the actual held-file bytes.
        self.assertEqual(observe.call_count, 2)
        self.assertNotIn("receipt.json", observe.call_args.args[1])


if __name__ == "__main__":
    unittest.main()
