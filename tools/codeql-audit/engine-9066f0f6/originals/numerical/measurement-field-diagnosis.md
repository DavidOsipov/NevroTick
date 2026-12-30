# Downstream field-resolution diagnostic

The coordinator reports that original measurement inventory attempt 01 selected
18 of the independent 22 expected rows. Only the four coordinate/remainder
consumer rows are absent. This note does not replace that first attempt or
change its original expectations. The original dependent flow remains unstarted.

The product source selects `CheckedLocal.walls` into `[t1, after, t4]` at
`measurement.rs:545`, then uses `t1.coordinate`, `t4.coordinate`, `t1.remainder`
and `t4.remainder` at lines 554 and 557. All four should resolve to fields of
`ConvertedWall` according to the source's Rust types. The query's argument and
element positions match the source. Its resolved-field requirement is stricter
than selecting the syntax alone.

Pinned `TypeInference.qll` SHA-256:
`38432a7e1e55b4310e3c518d28ecc7d1beeddc891a1063a82758297c0f285799`.
Primary-source observations:

- Lines 2083-2084 admit only `TupleStructPat` or `StructPat` into constructor
  deconstruction matching.
- Lines 2120-2127 explicitly describe and implement that constructor matching.
- Lines 2991-2995 propagate array literal element types into the array type.
- Lines 3068-3079 propagate tuple pattern element types.
- Lines 3082-3090 propagate `Result`/`Option` payload types through `?`.
- A full literal `SlicePat` search of this file has no result. The pack has a
  data-flow slice-pattern read step, but no corresponding explicit slice-pattern
  element step in this type-inference implementation.

These facts support a nested slice-pattern element type-inference gap as a
diagnosis, but do not prove the exact observed runtime result. The separate
`MeasurementFieldDiagnostic.ql` compares seven syntax-selected field accesses:
three `check_local` controls whose containers have explicit `ConvertedWall`
bindings, and the four consumer fields after the nested slice destructure.
It reports syntactic field/container, inferred type, resolved field owner and
call target separately, with explicit unresolved fallbacks. No result of the
diagnostic has been observed by this author, and no analyzer was launched.

The separately named `WholeObjectReturnInventory.ql` answers a narrower useful
question: does the complete returned `CheckedLocal` object reach the actual
caller's question-mark payload use? Its five source-derived prerequisites bind
the exact two functions, whole-object source, scalar negative-control source,
and caller sink. The unchanged model additionally requires the returned object
and caller's struct destructure to resolve the same `CheckedLocal.walls` and
`CheckedLocal.observed_residual_ns` fields. This does not depend on inferring
the nested array elements as `ConvertedWall`.

The narrow inventory does not lower the original 22-row oracle or recover the
unresolved downstream fields. A positive decoded path would establish only a
return transfer. Positional wall identity, exact arithmetic, accepting branch
truth, freshness and current authority require their separate source and
behavioral observations. No path result or diagnostic has yet been observed
by this author.
