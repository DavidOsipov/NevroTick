---
name: "qa-regression-selection"
description: "Choose the smallest justified NevroTick regression set while accounting for indirect consumers, targets, features and recovery paths."
---

# Select affected regression checks

Read [the testing contract](../CONTRACT.md).

Inspect actual patch/producer → state → consumer paths: serializers, constructors, OS adapters, generated code, fixtures, features/dependencies, installer/UI consumers. Test names alone are no impact map.

For each changed guarantee or material claim in an exploratory review,
check both the producing module's tests and its consumers in the selected
target and feature set. Compare their inputs, calls and assertions with
the discovery list before selecting tests. Prefer the smallest set
that would distinguish the expected result from a plausible wrong one at
the consumer. Equal inputs can hide swapped roles. Use unequal inputs and
check the signed result when direction matters. Retain a healthy neighbor,
original failures and relevant recovery or cross-worker cases. Separate
host results from required Windows observations.

Trace both sides of a numerical assertion. Comparing a consumer field
with the producer's output checks forwarding. For arithmetic, derive the
expectation independently from the same raw inputs. Check that the assertion
would reject the competing result after rounding and tolerance.

For a handoff or delayed completion, ask which assertion would fail if
the successor supplied each field attributed to the original operation.
Choose values that remain distinct after conversion and rounding. A different
revision cannot distinguish equal deadlines. Preserve the event order and
terminal result under review. For example, switching policies after a reply
but before settlement tests a different history from switching during the
wait and receiving a stale result. Credit each field only where the consumer
can distinguish its origin. Equal values can still test a shared boundary.

When a setting changes which condition wins, prefer a paired case that
varies that setting alone. Check the original event, selected reason and
resulting state in each case. For a claim about a later action, match its
assertion to the same conditions. A separate happy path can miss the distinction.

For a combined history, identify the case or table row that exercises
the conditions together. Check which scripted inputs were consumed and
what each counter measures. An early exit before a scheduled deadline
read leaves simultaneous expiry open. Distinguish preparing the next
operation from executing it.

For executed checks, link the claim to the exact binary and test ID,
distinguishing input or event order, expected observation and actual result.
Reconcile discovery, selection and execution. If a more direct test was
filtered, ignored or unavailable, explain which executed assertion covers
the same distinction or leave it open. A helper call without that assertion
provides only indirect evidence. Propose a focused case for a remaining gap.
For a [focused flow report](../references/codeql-data-flow.md#check-reported-test-observations),
preserve the exact case and assertion sites with the original run. Select a
test of the returned field for an output claim. A reread of the input
can pass even if the output discarded that field.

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

Preserve doctests where in scope. Use [Rust techniques](../references/rust-techniques.md)
for target, feature and runner selection.
