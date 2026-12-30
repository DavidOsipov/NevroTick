#!/usr/bin/env python3
"""New export replay. Historical receipts/runners remain unchanged.
The four observation helper functions below are copied verbatim from the original
engine-tests.py. This runner preserves fresh raw output/discovery/JUnit evidence,
and reuses one admitted build for the three exact historical selections.
"""
import argparse, datetime, hashlib, json, os, shutil, sys, tempfile, time
from pathlib import Path
from xml.etree import ElementTree as ET
PACKAGE = "nevrotick-engine"
ROW = "product-tests:" + PACKAGE

def digest(obj):
    return hashlib.sha256(json.dumps(obj, sort_keys=True, separators=(",", ":")).encode()).hexdigest()

def require(condition, reason):
    if not condition:
        raise ValueError(reason)

def discovery(output):
    """Check the exact filtered library selection before allowing test execution."""
    def unique(pairs):
        fields = dict(pairs)
        require(len(fields) == len(pairs), "Duplicate discovery field")
        return fields

    line, = (line for line in output.splitlines() if line.startswith("{"))
    listing = json.loads(line, object_pairs_hook=unique)
    matched = set()
    count = 0
    for owner, suite in listing["rust-suites"].items():
        cases = suite["testcases"]
        require(verify.test_suite_belongs_to(owner, PACKAGE) and suite["binary-id"] == owner
                and suite["package-name"] == PACKAGE, "Unexpected binary")
        require(suite["status"] == "listed" or (suite["status"] == "skipped" and not cases),
                "Incomplete listing")
        for name, case in cases.items():
            count += 1
            status = case["filter-match"]["status"]
            if status == "matches" and case["ignored"] is False:
                matched.add((owner, name))
            else:
                require(status == "mismatch", "Unexpected filtering outcome")
    require(count == listing["test-count"] and matched == EXPECTED, "Unexpected discovered test set")
    return count

def observe(xml):
    """Only filtered neighbors may be skipped. Check every test and suite total."""
    root = ET.fromstring(xml)
    require(root.tag == "testsuites" and root.get("name") == "nevrotick", "Unexpected JUnit root")
    owners, seen, passed = set(), set(), set()
    for suite in root:
        owner = suite.get("name", "")
        require(suite.tag == "testsuite" and owner not in owners and verify.test_suite_belongs_to(owner, PACKAGE),
                "Unexpected JUnit suite")
        owners.add(owner)
        for test in suite:
            identity = (owner, test.get("name"))
            require(test.tag == "testcase" and test.get("classname") == owner
                    and identity[1] and identity not in seen, "Invalid or duplicate test identity")
            seen.add(identity)
            if identity in EXPECTED:
                require(not len(test), f"Selected test did not pass cleanly: {identity}")
                passed.add(identity)
            else:
                require([child.tag for child in test] == ["skipped"], "Unplanned test outside selection")
    for node in (root, *root):
        for field, n in (("tests", len(node.findall(".//testcase"))),
                         ("skipped", len(node.findall(".//skipped"))), ("errors", 0), ("failures", 0)):
            require(node.get(field) == str(n), f"Contradictory JUnit {field} total")
    require(passed == EXPECTED, "Missing selected test")
    return len(seen) - len(passed)

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo',type=Path,required=True)
    parser.add_argument('--toolchain',type=Path,required=True)
    parser.add_argument('--nextest',type=Path,required=True)
    parser.add_argument('--vendor',type=Path,required=True)
    parser.add_argument('--output',type=Path,required=True)
    args=parser.parse_args()
    global verify, EXPECTED
    repo,toolchain,nextest,vendor=(p.resolve(strict=True) for p in (args.repo,args.toolchain,args.nextest,args.vendor))
    output=args.output.resolve()
    output.mkdir(parents=True,exist_ok=False)
    archive=Path(__file__).resolve().parents[1]
    groups=json.loads((archive/'derived/exact-test-identities.json').read_text())['groups']
    sys.dont_write_bytecode=True
    sys.path.insert(0,str(repo/'scripts'))
    import verify
    from verify_engine_semantics import CARGO_CONFIG, DISK_RESERVE
    started=datetime.datetime.now(datetime.timezone.utc).isoformat()
    deadline=time.monotonic()+900
    def guard():
        if time.monotonic()>=deadline:return 'EXPORT_REPLAY_DEADLINE'
        if shutil.disk_usage(output).free<DISK_RESERVE:return 'EXPORT_REPLAY_DISK_RESERVE'
        return None
    def check():
        reason=guard()
        if reason:raise RuntimeError(reason)
    check()
    context=verify.ENV.require_cargo_context(repo)
    policy,files=verify.admit_product(repo)
    historical_inputs=json.loads((archive/'identity/source-inputs.json').read_text())['source_sha256']
    require(files==historical_inputs,'Product bytes differ from the archived candidate input map')
    tools=verify.admit_tools(repo,toolchain,nextest,'portable')
    dependencies=verify.admit_vendor(vendor,policy)
    script_hash=verify.sha256(Path(__file__))
    info={'execution_kind':'NEW_EXPORT_REPLAY_NOT_ORIGINAL_PASS','candidate':'64339813387ae7d52816ba06100612142d1b786e','started_utc':started,'source_sha256':digest(files),'source_inputs':files,'tools':tools,'vendor_sha256':digest(dependencies),'runner_sha256':script_hash,'budget_seconds':900,'build_reused_between_selections':True,'groups':{}}
    (output/'replay-start.json').write_text(json.dumps(info,indent=2)+'\n')
    with tempfile.TemporaryDirectory(prefix='engine-export-replay-') as directory:
        work=Path(directory)/'work'
        source=Path(directory)/'source'
        (work/'fixture').mkdir(parents=True)
        (work/'cargo-home').mkdir()
        (work/'cargo-home/config.toml').write_bytes(CARGO_CONFIG)
        for name in files:
            check()
            target=source/name
            target.parent.mkdir(parents=True,exist_ok=True)
            shutil.copyfile(repo/name,target)
        require(verify.inventory(source)==files,'Source snapshot changed')
        config=source/'.config/nextest.toml'
        config.write_text(verify.product_nextest(config.read_text()))
        effective={**files,'.config/nextest.toml':verify.sha256(config)}
        def run(label,argv,tag='boundary-control'):
            check()
            require(verify.inventory(source)==effective,'Staged inputs changed')
            invocation=verify.sandbox(toolchain,work,source,vendor,argv,nextest,lane='portable',label=label)
            limits=verify.command_resources('portable',label,argv)
            result=verify.ENV.run(invocation,cwd=repo,timeout=limits['wall_seconds'],environment={'PATH':'/usr/bin:/bin','NEVROTICK_SYNTHETIC_CREDENTIAL':'control'},max_output=4*1024**2,resource_guard=guard,wall_deadline=deadline)
            (output/(tag+'.json')).write_text(json.dumps(result,indent=2)+'\n')
            (output/(tag+'.log')).write_text(result['output'])
            print(json.dumps({'stage':tag,'exit_code':result['exit_code'],'failure':result['failure']}),flush=True)
            check()
            require(verify.inventory(source)==effective,'Staged inputs changed during run')
            return verify.ENV.require_ok(result)
        verify.boundary_control(run)
        require(not os.path.lexists(work/'target'),'Unexpected prior build output')
        for group,selection in groups.items():
            cases=selection['cases']
            EXPECTED={(PACKAGE,name) for name in cases}
            command=dict(verify.commands('portable',schema_version=policy['schema_version']))[ROW]
            command=[*command,'-E',' | '.join('test(='+name+')' for name in cases)]
            discovered=run('discovery:'+PACKAGE,verify.nextest_discovery_command(command),group+'-discovery')
            listed=discovery(discovered)
            (output/(group+'-discovery-output.txt')).write_text(discovered+'\n')
            verify.clear_test_report(ROW,work)
            run(ROW,command,group+'-tests')
            junit=work/'target/nextest/default/junit.xml'
            require(junit.is_file() and junit.resolve(strict=True)==junit and junit.stat().st_nlink==1 and junit.stat().st_size<=4*1024**2,'Invalid JUnit report')
            xml=junit.read_bytes()
            skipped=observe(xml)
            (output/(group+'.junit.xml')).write_bytes(xml)
            info['groups'][group]={'command':command,'listed':listed,'selected':len(cases),'passed':cases,'filtered_in_junit':skipped,'junit_sha256':hashlib.sha256(xml).hexdigest(),'original_junit_sha256':selection['original_junit_sha256'],'original_junit_available':False}
    require(verify.ENV.require_cargo_context(repo)==context and verify.admit_product(repo)==(policy,files) and verify.admit_tools(repo,toolchain,nextest,'portable')==tools and verify.admit_vendor(vendor,policy)==dependencies and verify.sha256(Path(__file__))==script_hash,'Replay input identity changed')
    check()
    info['status']='passed'
    info['finished_utc']=datetime.datetime.now(datetime.timezone.utc).isoformat()
    (output/'replay-receipt.json').write_text(json.dumps(info,indent=2)+'\n')
    print(json.dumps({'status':'passed','execution_kind':info['execution_kind'],'selected':sum(g['selected'] for g in info['groups'].values()),'junit_reports':len(info['groups'])}),flush=True)
if __name__=='__main__':
    main()
