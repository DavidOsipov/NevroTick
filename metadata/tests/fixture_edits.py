"""Distinguish an unavailable test input from a failure observed in the product."""

from __future__ import annotations

import ast


class FixtureUnavailable(Exception):
    """The intended challenge could not be constructed. No product verdict."""


def require_selector(matches: int) -> None:
    """Only a unique fixture location permits an edit, including byte fixtures."""
    if matches != 1:
        raise FixtureUnavailable("Fixture selector missing or ambiguous")


def inject_bytes(data: bytes, old: bytes, replacement: bytes) -> bytes:
    """Change the declared byte sequence once before exercising a receiver."""
    require_selector(data.count(old) if old != replacement else 0)
    return data.replace(old, replacement, 1)


def inject_source(text: str, old: str, replacement: str, *,
                  owner: str | None = None, statement: str | None = None) -> str:
    """Edit a direct statement of the selected owner, never an unrelated match."""
    require_selector(text.count(old))
    changed: str = text.replace(old, replacement, 1)
    try:
        tree: ast.Module = ast.parse(text)
        body: list[ast.stmt] = tree.body
        if owner is not None:
            functions: list[ast.FunctionDef] = [
                node for node in body if isinstance(node, ast.FunctionDef) and node.name == owner
            ]
            require_selector(len(functions))
            body = functions[0].body
        selector: str = old.lstrip("\n")
        line: int = text.count("\n", 0, text.index(old) + len(old) - len(selector)) + 1
        matches: list[str] = [
            ast.get_source_segment(text, node) or "" for node in body
            if isinstance(node, (ast.Assign, ast.AnnAssign, ast.Return, ast.If))
            and node.lineno <= line <= (node.end_lineno or node.lineno)
        ]
        if (len(matches) != 1 or not matches[0].startswith(statement or selector)
                or selector not in matches[0]):
            raise FixtureUnavailable("Fixture missed the intended statement")
        compile(changed, "<fixture>", "exec", dont_inherit=True)
        # A unique match can be in a comment or otherwise leave the program intact.
        if ast.dump(tree) == ast.dump(ast.parse(changed)):
            raise FixtureUnavailable("Fixture left the syntax tree unchanged")
    except (SyntaxError, ValueError) as error:
        raise FixtureUnavailable("Fixture did not produce valid Python") from error
    return changed
