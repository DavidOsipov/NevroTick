# Replay the three Engine selections

Use [the live driver](replay-behavior.py) for future runs. It reads the
[sealed snapshot](engine-64339813/README.md) at
`64339813387ae7d52816ba06100612142d1b786e` and reuses its discovery and
JUnit checks. The command in that snapshot documents the historical runner,
which can lose XML on a failed command or a parsing error.

From the current repository root, verify the snapshot and exercise the
collector with synthetic commands.

```sh
python3 -I -B tools/codeql-audit/engine-64339813/portable/verify-evidence.py
python3 -I -B -X dev -Werror tools/codeql-audit/test_replay_behavior.py -v
python3 -I -B -X dev -Werror .agents/skills/testing/qa-data-flow-analysis/scripts/test_nextest_evidence.py -v
```

## Run in an admitted offline environment

Use the original Linux isolation, exact historical product checkout, matching
tools and admitted vendor tree. Choose private storage outside both checkouts
where the test binaries can execute. Allow for the build, evidence and 5 GiB
of spare space. The driver stages the disposable build under the new output
directory on the same device. It checks free space on that volume and a
shared 900-second deadline. Those checks do not reserve space.

Create a fresh directory for each attempt. Keep the outer log beside the
evidence so that exceptions, command failures and secondary capture or
cleanup errors survive. Preserve the command exit status.

```sh
umask 077
run_dir=$(mktemp -d /absolute/private/engine-replay.XXXXXXXX) || exit 1
python3 -I -B -X dev -Werror tools/codeql-audit/replay-behavior.py \
  --repo /absolute/path/to/exact-checkout \
  --toolchain /absolute/path/to/1.101.0-x86_64-unknown-linux-gnu \
  --nextest /absolute/path/to/cargo-nextest \
  --vendor /absolute/path/to/admitted-vendor \
  --output "$run_dir/evidence" >"$run_dir/replay.log" 2>&1
```

## Check what survived

`replay-start.json` binds the driver, [retention helper](../../.agents/skills/testing/qa-data-flow-analysis/scripts/nextest_evidence.py)
and historical inputs. Setup and discovery each keep their own raw JSON.
Each test group gets a separate directory. The helper clears the preceding
report and saves the fresh `junit.xml` (up to 4 MiB) and `result.json` before
checking status, staged inputs or XML. An interruption can leave partial XML
without a command result. Keep failures and their original files.

The driver writes a relative `SHA256SUMS` for the raw records and checks
them against the original bytes before removing staging. After rechecking
its inputs, it reads the records and manifest again before publishing
`replay-receipt.json`. For a successful command, also run
`(cd "$run_dir/evidence" && sha256sum -c SHA256SUMS)`. A failed attempt can
have a partial manifest or no manifest. A manifest alone grants no pass.

The driver matches the JUnit root UUID to the single nextest run ID in
that command’s captured output. Each selection needs a distinct run.
A mismatch stops before the next discovery and leaves both originals for
inspection. The receipt records the verified UUID for each group.

Discovery and JUnit must agree on every case, including skipped neighbors.
The three selections cover 8, 10 and 12 distinct cases, 30 in total. Keep
new results separate from the originals and review private data before any
export under the [first-run retention rules](../../.agents/skills/testing/references/codeql-data-flow.md#preserve-the-first-run).
