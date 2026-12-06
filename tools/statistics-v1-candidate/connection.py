"""Create the private in-memory Q V1 writer connection and admit its schema.

The caller takes ownership of the same-thread connection and closes it. It
uses reviewed statements and explicit SQL transactions. The factory verifies
that the DDL in the trusted checkout matches the reviewed Git blob. Persisted
database reopen and migration need separate admission.
"""

from contextlib import closing
from hashlib import sha256
from pathlib import Path
import sqlite3


_DDL = Path(__file__).resolve().with_name("schema.sql")
_DDL_SHA256 = "31cd420e6b33d0ae08fd2221d5dfe6b330d12e69e14868f5e75544f9c2122c40"
_MAX_DDL_BYTES = 32 * 1024
_MAX_CATALOG_ROWS = 64
# These are per-statement and per-value/row fixture ceilings, independent of
# the still-open complete-family budget and writer work/resource profile.
_LIMITS = (
    (sqlite3.SQLITE_LIMIT_ATTACHED, 0),
    (sqlite3.SQLITE_LIMIT_LENGTH, 32 * 1024),
    (sqlite3.SQLITE_LIMIT_SQL_LENGTH, 32 * 1024),
)
_CONFIG = (
    ("DEFENSIVE", True),
    ("TRUSTED_SCHEMA", False),
    ("ENABLE_TRIGGER", False),
    ("ENABLE_VIEW", False),
)
_PRAGMA_EXPECTED = (
    ("PRAGMA foreign_keys", [(1,)]),
    ("PRAGMA ignore_check_constraints", [(0,)]),
    ("PRAGMA defer_foreign_keys", [(0,)]),
    ("PRAGMA writable_schema", [(0,)]),
    ("PRAGMA temp_store", [(2,)]),
)
_CatalogRow = tuple[str, str, str, str | None]
_Catalog = tuple[_CatalogRow, ...]


def _read_ddl() -> str:
    with _DDL.open("rb") as stream:
        data = stream.read(_MAX_DDL_BYTES + 1)
    if len(data) > _MAX_DDL_BYTES:
        raise ValueError("candidate-ddl-bound")
    # Both connections consume the same verified bytes. Pin the LF Git blob
    # before either is opened so content substitution cannot redefine both.
    if sha256(data).hexdigest() != _DDL_SHA256:
        raise ValueError("candidate-ddl-digest-mismatch")
    return data.decode("utf-8")


def _config(name: str) -> int:
    return getattr(sqlite3, "SQLITE_DBCONFIG_" + name)


def _configure(db: sqlite3.Connection) -> None:
    for name, enabled in _CONFIG:
        db.setconfig(_config(name), enabled)
    # Unlike setting ENABLE_LOAD_EXTENSION alone, this disables both the
    # native entry point and the SQL function.
    db.enable_load_extension(False)
    for category, limit in _LIMITS:
        db.setlimit(category, limit)
    db.execute("PRAGMA foreign_keys = ON").close()
    db.execute("PRAGMA temp_store = MEMORY").close()


def _rows(
    db: sqlite3.Connection, statement: str, args: tuple[int, ...] = (),
) -> list[tuple[object, ...]]:
    with closing(db.execute(statement, args)) as cursor:
        return cursor.fetchall()


def _verify_connection(db: sqlite3.Connection) -> None:
    if db.in_transaction or db.autocommit is not True or db.row_factory is not None:
        raise ValueError("candidate-connection-mode")
    if _rows(db, "PRAGMA database_list") != [(0, "main", "")]:
        raise ValueError("candidate-database-scope")
    for name, enabled in _CONFIG:
        if db.getconfig(_config(name)) is not enabled:
            raise ValueError("candidate-setting-unavailable")
    if db.getconfig(_config("ENABLE_LOAD_EXTENSION")):
        raise ValueError("candidate-setting-unavailable")
    for query, expected in _PRAGMA_EXPECTED:
        if _rows(db, query) != expected:
            raise ValueError("candidate-setting-unavailable")
    for category, limit in _LIMITS:
        if db.getlimit(category) != limit:
            raise ValueError("candidate-limit-unavailable")


def _catalog(db: sqlite3.Connection) -> _Catalog:
    # Read one overflow sentinel. Sort the bounded result in Python so SQLite
    # does not have to sort all schema rows before applying LIMIT.
    rows = _rows(db, "SELECT type, name, tbl_name, sql FROM main.sqlite_schema LIMIT ?",
                 (_MAX_CATALOG_ROWS + 1,))
    if not rows or len(rows) > _MAX_CATALOG_ROWS:
        raise ValueError("candidate-catalog-bound")
    catalog: list[_CatalogRow] = []
    for row in rows:
        if len(row) != 4:
            raise ValueError("candidate-catalog-row")
        kind, name, table, definition = row
        if (
            type(kind) is not str or type(name) is not str or type(table) is not str
            or (definition is not None and type(definition) is not str)
        ):
            raise ValueError("candidate-catalog-row")
        catalog.append((kind, name, table, definition))
    return tuple(sorted(catalog, key=lambda row: row[:3]))


def _verify_catalog(db: sqlite3.Connection, expected: _Catalog) -> None:
    if _catalog(db) != expected:
        raise ValueError("candidate-schema-mismatch")


def _initialize(db: sqlite3.Connection, ddl: str) -> None:
    _configure(db)
    _verify_connection(db)
    db.executescript(ddl).close()
    _verify_connection(db)


def _open_candidate() -> sqlite3.Connection:
    """Return an admitted, empty Q V1 fixture store or close it on failure."""
    if not hasattr(sqlite3.Connection, "autocommit"):
        raise ValueError("candidate-runtime-unavailable")
    ddl = _read_ddl()
    try:
        # SQLite presents its own normalized definitions and implicit indexes.
        # Use the same runtime on the checked-in DDL to obtain the expectation.
        with closing(sqlite3.connect(":memory:", autocommit=True)) as reference:
            _initialize(reference, ddl)
            expected = _catalog(reference)
        db = sqlite3.connect(":memory:", autocommit=True)
        try:
            _initialize(db, ddl)
            _verify_catalog(db, expected)
        except BaseException:
            db.close()
            raise
    except (AttributeError, sqlite3.ProgrammingError, sqlite3.NotSupportedError) as cause:
        raise ValueError("candidate-runtime-unavailable") from cause
    return db
