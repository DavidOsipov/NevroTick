"""Require the matching product inputs from a successful default dependency lane."""
from pathlib import Path
import hashlib, json, sys, time
root = Path("/workspace/NevroTick")
base = Path(__file__).resolve().parent
batch = (base / "admission").resolve()
metadata = batch / "metadata.json"
receipt = json.loads((batch / "results/dependencies.json").read_bytes())
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
if (receipt.get("status") != "passed" or receipt.get("dependency_profile") != "default"
        or receipt["advisory_receipt_sha256"] != digest(metadata)
        or not receipt["source_sha256"]
        or any(digest(root/name) != expected for name,expected in receipt["source_sha256"].items())):
    sys.exit("Dependency lane or source mismatch. Review changed inputs.")
age = time.time() - json.loads(metadata.read_bytes())["acquired_unix"]
if not 0 <= age <= 86400:
    sys.exit("Refresh the dependency receipt with /workspace/engine-qa dependencies")
print("Default dependency lane passed. Checked", len(receipt["source_sha256"]), "inputs. Metadata age %.1f h." % (age / 3600))
