"""Reconcile bounded raw tables with source-derived expectations."""
from pathlib import Path
import hashlib, json, subprocess, sys
BASE = Path(__file__).resolve().parent
dest = Path(sys.argv[1])
name = dest.stem
mapping = {"LinkedCalls": "calls", "EngineEndpoints": "endpoints", "ReferencePairs": "pairs", "BrokenReferencePairs": "pairs"}
if name not in mapping or not 0 < dest.stat().st_size <= 4 * 1024**2:
    sys.exit("Unexpected input name or file size")
def read(operation):
    raw = subprocess.check_output(["/workspace/codeql", "bqrs", operation, "--format=json", dest], timeout=30)
    if len(raw) > 4 * 1024**2:
        sys.exit("Oversized BQRS output")
    dest.with_suffix("." + operation + ".json").write_bytes(raw)
    return json.loads(raw)
table, = read("info")["result-sets"]
n = table["rows"]
if table["name"] != "#select" or type(n) is not int or not 0 < n <= 4096:
    sys.exit("Missing or unexpected table")
values = read("decode")["#select"]["tuples"]
expected = json.loads((BASE / "expect" / (mapping[name]+".json")).read_bytes())
if n != len(values):
    sys.exit("Partial BQRS decode")
def canonical(rows):
    return sorted(json.dumps(row) for row in rows)
matches = canonical(values) == canonical(expected)
if name == "BrokenReferencePairs":
    if matches or canonical(values) != canonical([[0, "row", 519]]):
        sys.exit(f"Broken selector did not drop exactly the anchor: {values}")
    verdict = "rejected as expected (anchor missing)"
elif not matches:
    sys.exit(f"Source-derived expectation mismatch in {name}: {values}")
else:
    verdict = "exact match"
print(name, n, "rows", verdict, "sha256", hashlib.sha256(dest.read_bytes()).hexdigest())
