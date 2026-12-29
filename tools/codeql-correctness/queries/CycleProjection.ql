// SPDX-License-Identifier: GPL-2.0-only
/** Check synthetic observation age, Q33 phase, affine projection and returned distance. */

import Roles

private predicate projection(Function f) {
  f.getName().getText() = "measured_input" and
  f.getLocation().getFile().getRelativePath() =
    ["", "healthy/", "faulty/"] +
      "crates/nevrotick-engine/src/nts_ke_experiment/recovery/history_worker/phase/cycle.rs"
}

private string digits(Expr e) { result = e.(LiteralExpr).getTextValue().replaceAll("_", "") }

private string operation(CallExpr call) {
  result = call.getFunction().(PathExpr).getPath().getQualifier().getText() + "::" + callee(call)
}

private string rowField(Function f, FieldExpr field) {
  exists(IndexExpr slot, FieldExpr series |
    slot = field.getContainer() and
    series = slot.getBase() and
    inputAt(f, series.getContainer(), 0) and
    result = "epoch." + member(series) + "[" + digits(slot.getIndex()) + "]." + member(field)
  )
}

/** Elapsed time is in ns. A midpoint stored as floor(ns) plus a half-bit is 0.5 ns later. */
private predicate midpoint(Function f, Expr e, string name, string wanted, string got) {
  exists(CallExpr convert, MethodCallExpr delta |
    convert = binding(f, "elapsed") and
    e = convert and
    delta = checkedOperation(arg(convert, 0)) and
    inputAt(f, delta.getReceiver(), 1) and
    name = "elapsed" and
    wanted = "Duration::from_nanos(at.checked_sub(epoch.rows[2].midpoint_ns))" and
    got =
      operation(convert) + "(at." + method(delta) + "(" +
        rowField(f, delta.getPositionalArgument(0)) + "))"
  )
  or
  exists(BinaryExpr age, MethodCallExpr seconds, IfExpr correction |
    age = binding(f, "age") and
    e = age and
    seconds = age.getLhs() and
    binding(f, "elapsed") = initializer+(seconds.getReceiver()) and
    correction = age.getRhs() and
    name = "age" and
    wanted = "elapsed.as_secs_f64-epoch.rows[2].half?0.5e-9:0.0" and
    got =
      "elapsed." + method(seconds) + age.getOperatorName() + rowField(f, correction.getCondition()) +
        "?" + digits(correction.getThen().getTailExpr()) + ":" +
        digits(correction.getElse().(BlockExpr).getTailExpr())
  )
}

/** Convert the signed Q33 anchor by 2^33 and the retreat by 10^9 ns per second. */
private predicate anchor(Function f, Expr e, string name, string wanted, string got) {
  exists(BinaryExpr anchorSum, BinaryExpr binaryScale, BinaryExpr nsScale, BinaryExpr pulse |
    anchorSum = binding(f, "anchor") and
    e = anchorSum and
    binaryScale = anchorSum.getLhs() and
    nsScale = anchorSum.getRhs() and
    operation(binaryScale.getLhs()) = "f64::from" and
    operation(nsScale.getLhs()) = "f64::from" and
    pulse = arg(binaryScale.getLhs(), 0) and
    inputAt(f, pulse.getRhs(), 3) and
    inputAt(f, arg(nsScale.getLhs(), 0), 2) and
    name = "anchor" and
    wanted = "(BASE_Q33+pulse_q33)/8589934592.0+retreat_ns/1000000000.0" and
    got =
      "(" + ident(pulse.getLhs()) + pulse.getOperatorName() + "pulse_q33)" +
        binaryScale.getOperatorName() + digits(binaryScale.getRhs()) + anchorSum.getOperatorName() +
        "retreat_ns" + nsScale.getOperatorName() + digits(nsScale.getRhs())
  )
}

private string coefficient(Function f, CallExpr call) {
  exists(IndexExpr slot, IndexExpr row, FieldExpr series |
    operation(call) = "f64::from_bits" and
    slot = arg(call, 0) and
    row = slot.getBase() and
    series = row.getBase() and
    inputAt(f, series.getContainer(), 0) and
    result =
      "epoch." + member(series) + "[" + digits(row.getIndex()) + "][" + digits(slot.getIndex()) +
        "]"
  )
}

/** The intercept is a time and the rate must be multiplied by the age in seconds. */
private predicate affine(Function f, Expr e, string name, string wanted, string got) {
  exists(BinaryExpr phase, BinaryExpr start, BinaryExpr drift |
    phase = binding(f, "phase") and
    e = phase and
    start = phase.getLhs() and
    drift = phase.getRhs() and
    binding(f, "anchor") = initializer+(start.getLhs()) and
    binding(f, "age") = initializer+(drift.getLhs()) and
    name = "phase" and
    wanted = "anchor+epoch.fit[0][0]+age*epoch.fit[1][0]" and
    got =
      "anchor" + start.getOperatorName() + coefficient(f, start.getRhs()) + phase.getOperatorName() +
        "age" + drift.getOperatorName() + coefficient(f, drift.getRhs())
  )
}

/** Associate delay, dispersion and skew with their positions in the root terms array. */
private string term(Function f, Expr use) {
  exists(LetStmt declaration, MethodCallExpr mapping, FieldExpr terms, Variable v, int i |
    declaration.getEnclosingCallable() = f and
    mapping = declaration.getInitializer() and
    method(mapping) = "map" and
    ident(mapping.getPositionalArgument(0)) = "from_bits" and
    terms = mapping.getReceiver() and
    member(terms) = "root_terms" and
    inputAt(f, terms.getContainer(), 0) and
    v = immutableVariable(use) and
    v.getPat() = declaration.getPat().(SlicePat).getPat(i) and
    (
      i = 0 and result = "delay"
      or
      i = 1 and result = "dispersion"
      or
      i = 2 and result = "skew"
    )
  )
}

private predicate outputs(Function f, Expr e, string name, string wanted, string got) {
  exists(TupleExpr pair |
    callee(f.getBody().getTailExpr()) = "Ok" and
    pair = arg(f.getBody().getTailExpr(), 0) and
    (
      e = pair.getField(0) and
      name = "return" and
      wanted = "phase" and
      got = ["phase", "anchor", "age"] and
      binding(f, got) = initializer+(e)
      or
      exists(BinaryExpr distance, BinaryExpr baseline, BinaryExpr growth |
        distance = pair.getField(1) and
        e = distance and
        baseline = distance.getLhs() and
        growth = distance.getRhs() and
        binding(f, "age") = initializer+(growth.getLhs()) and
        name = "distance" and
        wanted = "delay+dispersion+age*skew" and
        got =
          term(f, baseline.getLhs()) + baseline.getOperatorName() + term(f, baseline.getRhs()) +
            distance.getOperatorName() + "age" + growth.getOperatorName() + term(f, growth.getRhs())
      )
    )
  )
}

from Function f, Expr e, string name, string wanted, string got
where
  projection(f) and
  (
    midpoint(f, e, name, wanted, got)
    or
    anchor(f, e, name, wanted, got)
    or
    affine(f, e, name, wanted, got)
    or
    outputs(f, e, name, wanted, got)
  )
select "cycle-" + name, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
