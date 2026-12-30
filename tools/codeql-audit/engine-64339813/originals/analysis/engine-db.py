"""Retain a bounded, Cargo-free, linked source projection for Engine calculations."""
from pathlib import Path
import hashlib, json, os, runpy, shutil, subprocess, sys, tempfile, tomllib
ROOT = Path("/workspace/NevroTick")
BASE = Path(__file__).resolve().parent
QL = BASE.parent / "codeql"
REPO = "64339813387ae7d52816ba06100612142d1b786e"
def require(condition, detail):
    if not condition:
        sys.exit(detail)
def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()
def copy_id():
    subprocess.run(["/workspace/nevrotick-ql", "status"], check=True)
    snapshot = json.loads((QL / "app/verified.json").read_text())
    require(snapshot["commit"] == REPO, "Recheck source contracts, graph and expectations for new revision")
    manifests = {str(p.relative_to(ROOT)): sha(p) for p in sorted(ROOT.glob("crates/*/Cargo.toml"))}
    for p in manifests:
        require(subprocess.check_output(["git", "-C", ROOT, "show", REPO+":"+p]) == (ROOT/p).read_bytes(),
                "Changed member manifest: " + p)
    return dict(snapshot=snapshot, manifests=manifests, builder=sha(Path(__file__)))
before = copy_id()
if sys.argv[1:] == ["status"]:
    link = BASE / "linked"
    info = json.loads((link / "verified.json").read_text())
    require(before == info["identity"] and (link / "database/codeql-database.yml").is_file()
            and info["config"] == sha(link / "source/rust-project.json")
            and info["archive"] == sha(link / "database/src.zip"), "Linked database is out of date")
    print("Verified linked Engine library projection at", (link/"database").resolve())
    sys.exit()
require(sys.argv[1:] == ["create"], "Expected create or status")
work = Path(tempfile.mkdtemp(dir=BASE, prefix="projection-"))
src = work / "source"
app_src = (QL / "app/source").resolve()
spec = json.loads((app_src / "rust-project.json").read_text())
rust = Path(spec["sysroot"])
cfg = subprocess.check_output([rust/"bin/rustc","--print","cfg"], text=True).splitlines()
require('target_os="linux"' in cfg and 'target_arch="x86_64"' in cfg and 'test' not in cfg, "Wrong target cfg")
names = ["ntp-wire", "time-domain", "nevrotick-engine"]
crates = []
for name in names:
    rel = Path("crates") / name
    m = tomllib.loads((ROOT / rel / "Cargo.toml").read_text())
    deps = [{"crate":names.index(k), "name":k.replace("-", "_")} for k,v in m.get("dependencies",{}).items()
            if isinstance(v,dict) and "path" in v and not v.get("optional",False)]
    require(len(deps) == (2 if name == "nevrotick-engine" else 0), "Recheck local dependencies")
    for dep in deps:
        depname = names[dep["crate"]]
        require((ROOT/rel/m["dependencies"][depname]["path"]).resolve() == ROOT/"crates"/depname,
                "Unexpected dependency root")
    item, = (c for c in spec["crates"] if c["root_module"] == (rel / "src/lib.rs").as_posix())
    crates.append({**item, "cfg":cfg, "deps":deps})
    for path in sorted((ROOT / rel / "src").rglob("*.rs")):
        part = path.relative_to(ROOT)
        require(path.resolve(strict=True) == path and path.read_bytes()==(app_src/part).read_bytes(), "Changed source")
        (src / part).parent.mkdir(exist_ok=True, parents=True)
        shutil.copyfile(path, src/part)
project = src / "rust-project.json"
project.write_text(json.dumps({**spec, "crates":crates}, indent=2))
os.chdir(QL)
pack = runpy.run_path(str(ROOT / "tools/codeql-correctness/check.py"))
owner = pack["CommandCustody"]()
db = work/"database"
env = {"HOME":str(work), "PATH":f"{rust}/bin:/usr/bin:/bin", "LANG":"C.UTF-8",
       "CARGO_NET_OFFLINE":"true", "RAYON_NUM_THREADS":"2"}
pack["run_command"]([pack["CODEQL"],"database","create",db,"--language=rust","--build-mode=none",
                     f"--source-root={src}","--threads=2","--ram=5000"],env=env,timeout=600,custody=owner)
pack["check_inputs"](src,db)
require(not owner.pending and copy_id()==before, "Changed inputs or unconfirmed process cleanup")
(work/"verified.json").write_text(json.dumps(dict(identity=before,config=sha(project),archive=sha(db/"src.zip")),indent=2))
temp = work/"publish"
temp.symlink_to(work)
temp.replace(BASE/"linked")
print("Linked library database", db)
