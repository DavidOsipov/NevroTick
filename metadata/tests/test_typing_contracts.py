"""Resolve the authored annotation interfaces through an independent consumer."""

from __future__ import annotations

import ast
import importlib
import inspect
from pathlib import Path
import sys
from types import NoneType, TracebackType
import typing
import unittest


REPOSITORY = Path(__file__).resolve().parents[2]
MODULES = ("metadata", "metadata.pipeline", "metadata.pipeline.__main__",
           "metadata.pipeline.contract", "metadata.pipeline.delivery", "metadata.pipeline.fields",
           "metadata.pipeline.generate", "metadata.pipeline.text_policy")
PUBLIC_FUNCTIONS = {
    "metadata.pipeline.__main__": {"main"},
    "metadata.pipeline.contract": {"load_metadata", "validate_model"},
    "metadata.pipeline.delivery": {"delivery_contract", "verify_delivery"},
    "metadata.pipeline.generate": {"field_counts", "build_outputs", "generate", "check"},
    "metadata.pipeline.text_policy": {"require_text", "validate_source"},
}


class AnnotationContractTests(unittest.TestCase):
    def test_owned_annotations_are_resolved_and_public_interfaces_are_present(self) -> None:
        """Every authored definition remains readable by real type-hint consumers."""
        sys.path.insert(0, str(REPOSITORY))
        try:
            modules = {name: importlib.import_module(name) for name in MODULES}
        finally:
            sys.path.remove(str(REPOSITORY))
        observed: dict[tuple[str, str], dict[str, object]] = {}
        expected_methods: dict[tuple[str, str], dict[str, object]] = {
            ("metadata.pipeline.contract", "_OwnedDescriptor.__exit__"): {
                "kind": type[BaseException] | None,
                "primary": BaseException | None,
                "traceback": TracebackType | None,
                "return": NoneType,
            },
            ("metadata.pipeline.contract", "_OwnedDescriptor.fd"): {"return": int},
            ("metadata.pipeline.contract", "Component.emittable"): {"return": bool},
        }
        authored_methods: set[tuple[str, str]] = set()
        for module_name, module in modules.items():
            relative = module_name.replace(".", "/")
            expected = REPOSITORY / (relative + ("/__init__.py" if hasattr(module, "__path__") else ".py"))
            self.assertEqual(Path(module.__file__).resolve(), expected.resolve())
            source = ast.parse(expected.read_text(encoding="utf-8"))
            authored_functions = {node.name for node in source.body if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef))}
            authored_classes: dict[str, ast.ClassDef] = {
                node.name: node for node in source.body if isinstance(node, ast.ClassDef)
            }
            owned = {name: value for name, value in inspect.getmembers(module)
                     if (inspect.isfunction(value) or inspect.isclass(value)) and value.__module__ == module_name}
            self.assertEqual({name for name, value in owned.items() if inspect.isfunction(value)}, authored_functions)
            self.assertEqual({name for name, value in owned.items() if inspect.isclass(value)}, set(authored_classes))
            self.assertLessEqual(PUBLIC_FUNCTIONS.get(module_name, set()), authored_functions)
            before = {name: id(value) for name, value in vars(module).items()}
            for name, value in owned.items():
                hints = typing.get_type_hints(value, globalns=vars(module), include_extras=True)
                with self.subTest(module=module_name, definition=name):
                    observed[(module_name, name)] = hints
                    if inspect.isfunction(value):
                        self.assertIsNot(inspect.signature(value).return_annotation, inspect.Signature.empty)
                        self.assertIn("return", hints)
                if inspect.isclass(value):
                    # Class type hints do not include callable annotations.
                    # Select authored members only, excluding generated and inherited methods.
                    for member in authored_classes[name].body:
                        if not isinstance(member, (ast.FunctionDef, ast.AsyncFunctionDef)):
                            continue
                        definition: str = f"{name}.{member.name}"
                        key: tuple[str, str] = (module_name, definition)
                        authored_methods.add(key)
                        with self.subTest(module=module_name, definition=definition):
                            descriptor: object = vars(value)[member.name]
                            method: object = descriptor.fget if isinstance(descriptor, property) else descriptor
                            self.assertTrue(inspect.isfunction(method))
                            member_hints: dict[str, object] = typing.get_type_hints(
                                method, globalns=vars(module), localns=vars(value), include_extras=True)
                            self.assertIsNot(inspect.signature(method).return_annotation, inspect.Signature.empty)
                            self.assertIn("return", member_hints)
                            if key in expected_methods:
                                self.assertEqual(member_hints, expected_methods[key])
            self.assertEqual({name: id(value) for name, value in vars(module).items()}, before)
        self.assertTrue(observed)
        self.assertLessEqual(set(expected_methods), authored_methods)
        contract = modules["metadata.pipeline.contract"]
        generator = modules["metadata.pipeline.generate"]
        # Named callers retain their independently specified shape, beside the
        # whole authored-definition resolution check above.
        self.assertEqual(observed[("metadata.pipeline.__main__", "main")],
                         {"arguments": list[str] | None, "return": int})
        self.assertEqual(observed[("metadata.pipeline.contract", "load_metadata")],
                         {"root": Path, "source": Path | None, "stage": str, "return": contract.Metadata})
        self.assertEqual(observed[("metadata.pipeline.generate", "generate")],
                         {"root": Path, "output": Path, "source": Path | None, "stage": str,
                          "return": generator.CommandReport})
        signature: inspect.Signature = inspect.signature(generator.generate)
        stage: inspect.Parameter = signature.parameters["stage"]
        self.assertIs(stage.kind, inspect.Parameter.KEYWORD_ONLY)
        self.assertEqual(stage.default, "source")
        self.assertEqual(signature.bind(Path("source"), Path("output"), stage="source").arguments["stage"],
                         "source")
        with self.assertRaises(TypeError):
            signature.bind(Path("source"), Path("output"), None, "source")


if __name__ == "__main__":
    unittest.main()
