# NevroTick Engine timing checks

Use the checkout at `/workspace/NevroTick` with revision `64339813387ae7d52816ba06100612142d1b786e`. The helpers live outside the product checkout in `/workspace/.nevrotick-cloud/engine-64339813`. For investigation guidance, start with the repository's `.agents/skills/testing/qa-data-flow-analysis/SKILL.md` and its functional correctness reference.

## Run the checks

```bash
/workspace/engine-qa status
/workspace/engine-qa oracle
/workspace/engine-qa oracle 12 15 8 10
/workspace/engine-qa probe
/workspace/engine-qa test
```

- `status` checks the current source fingerprint, linked database, fixed queries, expected tables and default dependency receipt.
- `oracle` compares seven Rust reference vectors and four direction, equality and refusal controls. Supply row send, row read, anchor send and anchor read as unsigned nanosecond offsets from one origin. The example yields +9 half-nanosecond ticks. Swap the pairs for −9, use identical pairs for positive zero or reverse either pair for refusal. The calculation uses exact rational seconds and checks binary64 rounding against adjacent values. It assumes valid shared origins.
- `probe` checks nine endpoint rows, three cross-crate call targets and two local argument pairs. A deliberately incomplete selector must omit exactly the anchor. Inspect the BQRS files, table metadata and full decodes in the reported `results/probe.*` directory. The first compilation can take several minutes. The budget is 20 minutes with two threads and a 10,000 MB memory hint.
- `test` selects eight deterministic Engine library cases for midpoint, phase, deadline, completion, coherence and quality calculations. It checks discovery, executed identities, JUnit counts and unchanged inputs. Review the fresh receipt in `logs/`. The focused test scope excludes the optional Engine features, catalogue handoff changes, runtime CLI integration and full workspace qualification.

The default dependency receipt expires after 24 hours. Refresh it with `/workspace/engine-qa dependencies`. This needs network access for public metadata and a new directory under `batches/`. Both dependency and test commands require Linux user namespaces for the repository's isolated runner. Keep that isolation enabled. They recheck the vendor directory selected by `NEVROTICK_VENDOR` in `activate-tools.sh` against the selected repository policy. The query and arithmetic commands work offline without a dependency receipt.

## Try a custom Rust query

Place a new `.ql` file beside `/workspace/engine-queries/ReferencePairs.ql` for the locked Rust libraries. Leave the files in `input-digests` unchanged. Verify the intended callers, arguments and independently derived expectations before interpreting results.

```bash
/workspace/engine-qa run /workspace/engine-queries/LinkedCalls.ql
/workspace/engine-qa run /workspace/engine-queries/ReferencePairs.ql
```

Each custom run saves raw output in a fresh `results/custom.*` directory and displays up to 100 rows. Inspect the complete table with `/workspace/codeql bqrs info` and `/workspace/codeql bqrs decode --format=json` followed by the saved `.bqrs` path. Compare counts and actual selections, including missing and unexpected matches.

The linked projection uses the Engine, ntp-wire and time-domain library roots with two local dependency edges. It requests Linux host configuration and excludes test and optional feature flags. The wider `/workspace/nevrotick-ql` projection covers other crates, Windows and test syntax and both Engine features, without the local dependency edges. Both are source projections. Third-party bodies, macro expansion, generated UI and Windows runtime behavior require additional checks. Resolved calls alone cannot establish value flow between crates. Local argument flow leaves the sign, precision, shared origin and later state to independent checks.

After a pull, run `/workspace/nevrotick-ql refresh` for the wider projection. Review the graph, test cases, numerical expectations and selectors before preparing a new versioned Engine setup. Keep earlier results with their original revision.
