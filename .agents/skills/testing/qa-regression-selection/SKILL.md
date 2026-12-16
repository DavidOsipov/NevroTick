---
name: "qa-regression-selection"
description: "Choose the smallest justified NevroTick regression set while accounting for indirect consumers, targets, features and recovery paths."
---

# Select affected regression checks

Read [the testing contract](../CONTRACT.md).

Inspect actual patch/producer → state → consumer paths: serializers, constructors, OS adapters, generated code, fixtures, features/dependencies, installer/UI consumers. Test names alone are no impact map.

Map each changed guarantee/plausible regression to existing check/specific new case. Retain original failure/valid earlier controls; include failure/recovery seams/cross-worker interactions. Separate host/core checks/required Windows configurations.

For Windows service or pipe changes, map the relevant
[upstream cases](../../../../docs/supporting-reviews/windows-rust-ipc-upstream-lessons.md#pipe-lifecycle-comparisons)
to existing fixtures first. Record the endpoint, operation and timing each test
actually observes. Distinguish a simulated completion, an acknowledged close
and independent observation by the final consumer. Check platform gates and
ignored tests before crediting coverage.

Select the affected [disconnect and outcome case](../../../../docs/supporting-reviews/windows-service-security-and-ipc.md#three-different-disconnects).
Distinguish handler drain, native completion, durable result, delivery and
Core publication. Record which observer saw each claimed outcome.
A skipped or unenrolled installed case leaves that result open.

After root-cause confirmation, use [the bounded variant-search method](../references/defect-variants.md) for potentially relevant related occurrences. Calibrate on known defect; inspect each candidate; record unsearched areas. Pattern matches are not findings.

Apply [execution efficiency](../CONTRACT.md#execution-efficiency) to justify reused
results and unaffected excluded checks from current impact and identity evidence;
history/convenience insufficient. Unknown impact needs broader applicable
selection/explicit unresolved gap. Preserve declared full checkpoint gates;
no invented all-features/whole-suite mandate.

Verify discovery and actual execution for the selected tests, preserve doctests where in scope and invalidate prior evidence only for relevant changed state. Use [Rust techniques](../references/rust-techniques.md) for target/feature/runner selection.
