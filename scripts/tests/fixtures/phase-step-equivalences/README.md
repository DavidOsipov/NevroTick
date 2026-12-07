# Historical phase-step equivalence reader inputs

These 10 immutable source fixtures preserve the exact preimages used by the
existing phase-step mutation-diff and review recognizers. They are inert reader
test data, not executed compiler or mutation results, proof evidence, or current
product qualification.

Captured verbatim from repository commit
`1cd8ac2be0be719f87364140bc6b4bc670e58875`, all source hashes match the
unchanged `PHASE_STEP_EQUIVALENCE_REVIEWS` catalog. The `.txt` suffix marks inert
fixtures; original paths, byte offsets, line positions, copyright and licence
notices remain intact. Combined fixture payload: 406,593 bytes.

The test setup uses the existing bounded descriptor-based reader and verifies
each source against its historical catalog hash. CI needs no Git history,
network, compiler, private report or previously built artifact to read them.
The synthetic current nine-owner reader tests also reuse the exact
`time-domain/src/lib.rs` preimage for their product-only dependency binding.
The actual runtime admission function still rejects current changed source
against these historical reviews, even with its outer candidate rebound.
Neither the runtime catalog nor the current campaign admission is changed.
