"""Supply the cloud's existing HTTPS proxy and certificate settings to the pinned metadata runner."""
import os
from pathlib import Path
import runpy, sys
s=runpy.run_path('/workspace/NevroTick/scripts/refresh-product-advisories.py')
snapshot=s['SNAPSHOT']
original=snapshot.run
def acquire(command,*,cwd,environment):
    environment=environment.copy()
    for k in ['HTTP_PROXY','HTTPS_PROXY','NO_PROXY','http_proxy','https_proxy','no_proxy','SSL_CERT_FILE','SSL_CERT_DIR']:
        if os.getenv(k):
            environment[k]=os.environ[k]
    if 'SSL_CERT_FILE' in environment:
        environment['CARGO_HTTP_CAINFO']=environment['SSL_CERT_FILE']
    return original(command,cwd=cwd,environment=environment)
snapshot.run=acquire
sys.exit(s['main']())
