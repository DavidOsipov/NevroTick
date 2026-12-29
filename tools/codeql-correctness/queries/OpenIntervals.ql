// SPDX-License-Identifier: GPL-2.0-only
/** Distinguish open intersection from the enclosing hull, including the touching case. */

import Roles

private predicate interval(Function f, string name) {
  owner(f, "nevrotick-engine/src/roughtime/interval.rs",
    "<nevrotick_engine::roughtime::interval::ExactInterval>::" + name)
}

private string endpoint(FieldExpr e) { result = ident(e.getContainer()) + "." + member(e) }

private string reduction(MethodCallExpr op) {
  result =
    endpoint(op.getReceiver()) + "." + method(op) + "(" + endpoint(op.getPositionalArgument(0)) +
      ")"
}

private string bound(Function f, Expr use) {
  result = ["lower", "upper"] and binding(f, result) = initializer+(use)
}

private predicate intersection(Function f, Expr e, string rule, string wanted, string got) {
  interval(f, "intersect") and
  (
    rule = ["lower", "upper"] and
    e = binding(f, rule) and
    (
      rule = "lower" and wanted = "self.lower.max(other.lower)"
      or
      rule = "upper" and wanted = "self.upper.min(other.upper)"
    ) and
    got = reduction(e)
    or
    exists(MethodCallExpr outcome, BinaryExpr cmp |
      outcome = f.getBody().getTailExpr() and
      method(outcome) = "then_some" and
      cmp = outcome.getReceiver().(ParenExpr).getExpr() and
      e = cmp and
      rule = "overlap" and
      wanted = "lower<upper" and
      got = bound(f, cmp.getLhs()) + cmp.getOperatorName() + bound(f, cmp.getRhs())
    )
  )
}

private predicate enclosure(Function f, Expr e, string rule, string wanted, string got) {
  interval(f, "hull") and
  exists(string field |
    (
      field = "lower" and wanted = "self.lower.min(other.lower)"
      or
      field = "upper" and wanted = "self.upper.max(other.upper)"
    ) and
    rule = "hull-" + field and
    e = f.getBody().getTailExpr().(StructExpr).getFieldExpr(field).getExpr() and
    got = reduction(e)
  )
}

/** A fractional tick expands the upper bound only. */
private predicate nanos(Function f, Expr e, string rule, string wanted, string got) {
  interval(f, "outward_ns") and
  exists(TupleExpr pair |
    pair = f.getBody().getTailExpr() and
    (
      e = pair.getField(0) and
      rule = "floor" and
      wanted = "self.lower/RATE_DENOMINATOR" and
      got =
        endpoint(e.(BinaryExpr).getLhs()) + e.(BinaryExpr).getOperatorName() +
          ident(e.(BinaryExpr).getRhs())
      or
      e = pair.getField(1) and
      rule = "ceil" and
      wanted = "self.upper.div_ceil(RATE_DENOMINATOR)" and
      got =
        endpoint(e.(MethodCallExpr).getReceiver()) + "." + method(e) + "(" +
          ident(e.(MethodCallExpr).getPositionalArgument(0)) + ")"
    )
  )
}

from Function f, Expr e, string rule, string wanted, string got
where
  intersection(f, e, rule, wanted, got) or
  enclosure(f, e, rule, wanted, got) or
  nanos(f, e, rule, wanted, got)
select "open-" + rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
