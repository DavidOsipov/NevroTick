"""Compare full CodeQL tables against the independently fixed continuation oracle."""
from pathlib import Path
import hashlib
import json
import subprocess

BASE = Path(__file__).resolve().parent

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def canonical(rows):
    return sorted(json.dumps(row, separators=(",", ":")) for row in rows)

oracle = json.loads((BASE / "expect/modeled-reference-controls.json").read_text())
for line in (BASE / "continuation-query-inputs.sha256").read_text().splitlines():
    expected, filename = line.split(None, 1)
    assert digest(Path(filename)) == expected, "Changed frozen input: " + filename

receipts = []
failed_attempts = []
for title, expected_rows in oracle["variants"].items():
    matches = []
    for stamp in sorted((BASE / "results").glob("custom.*/query.sha256")):
        expected_hash, filename = stamp.read_text().strip().split(None, 1)
        if Path(filename).stem != title:
            continue
        assert digest(Path(filename)) == expected_hash, "Changed query: " + filename
        folder = stamp.parent
        if not (folder / "query.bqrs").is_file():
            failed_attempts.append({"query": title, "directory": str(folder), "stage": "no BQRS"})
            continue
        matches.append(folder)
    assert len(matches) == 1, (title, "Expected exactly one successful BQRS", matches)
    folder, = matches
    for operation in ("info", "decode"):
        output = subprocess.check_output(
            ["/workspace/codeql", "bqrs", operation, "--format=json", str(folder / "query.bqrs")],
            timeout=30,
        )
        assert len(output) <= 4 * 1024**2, "Oversized table"
        (folder / f"query.{operation}.json").write_bytes(output)
    tables = json.loads((folder / "query.info.json").read_text())["result-sets"]
    rows = json.loads((folder / "query.decode.json").read_text())["#select"]["tuples"]
    assert len(tables) == 1 and tables[0]["name"] == "#select"
    assert tables[0]["rows"] == len(rows), "Partial decode"
    assert canonical(rows) == canonical(expected_rows), (title, expected_rows, rows)
    matches_healthy = canonical(rows) == canonical(oracle["healthy"])
    assert matches_healthy == (title == "ModeledReferenceBoth"), "Broken control matched healthy oracle"
    receipts.append({
        "query": title, "directory": str(folder), "rows": len(rows),
        "expected": expected_rows, "actual": rows, "exact_variant_match": True,
        "healthy_expectation_matches": matches_healthy,
        "bqrs_sha256": digest(folder / "query.bqrs"),
    })
    print(title, len(rows), "exact variant match; healthy oracle", matches_healthy, flush=True)

receipt = {
    "candidate": "64339813387ae7d52816ba06100612142d1b786e",
    "model_sha256": digest(BASE / "queries/ReferencePrimitiveModel.qll"),
    "manifest_sha256": digest(BASE / "continuation-query-inputs.sha256"),
    "controls": receipts, "earlier_incomplete_attempts": failed_attempts,
    "scope": "Frozen product-call taint summary; no general library or arithmetic-correctness qualification",
}
output = BASE / "results/modeled-reference-verification.json"
output.write_text(json.dumps(receipt, indent=2) + "\n")
print("PASS", output, flush=True)
