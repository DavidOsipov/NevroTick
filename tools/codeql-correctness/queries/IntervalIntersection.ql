/** Intersection tightens both endpoints. The left witness belongs to closed intervals. */

import Roles

private predicate endpoint(Expr e, string rule, string wanted, string got) {
  exists(TupleExpr pair, MethodCallExpr op, int i |
    pair.getParentNode() instanceof MatchArm and
    op = pair.getField(i) and
    e = op and
    (
      i = 0 and rule = "intersection-lower" and wanted = "lower.max(lower)"
      or
      i = 1 and rule = "intersection-upper" and wanted = "upper.min(upper)"
    ) and
    got =
      ident(op.getReceiver()) + "." + method(op) + "(" + method(op.getPositionalArgument(0)) + ")"
  )
  or
  exists(BinaryExpr test |
    test = any(IfExpr branch).getCondition() and
    e = test and
    rule = "closed-support" and
    wanted = "lower<=witness && witness<=upper" and
    got =
      method(test.getLhs().(BinaryExpr).getLhs()) + test.getLhs().(BinaryExpr).getOperatorName() +
        ident(test.getLhs().(BinaryExpr).getRhs()) + " " + test.getOperatorName() + " " +
        ident(test.getRhs().(BinaryExpr).getLhs()) + test.getRhs().(BinaryExpr).getOperatorName() +
        method(test.getRhs().(BinaryExpr).getRhs())
  )
}

from Function f, Expr e, string rule, string wanted, string got
where
  owner(f, "time-core/src/selection.rs", "time_core::selection::common_witness") and
  e.getEnclosingCallable() = f and
  endpoint(e, rule, wanted, got)
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
