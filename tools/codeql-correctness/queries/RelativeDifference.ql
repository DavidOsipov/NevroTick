// SPDX-License-Identifier: GPL-2.0-only
/** Keep the direction, magnitude and exact seconds scale of each row-minus-anchor delta. */

import Roles

/** A direct borrow in cmp(&anchor) is a VariableAccess, but not a VariableReadAccess. */
private Variable immutableOperand(Expr use) {
  exists(Variable first |
    first = use.(VariableAccess).getVariable() and
    first.isImmutable() and
    (
      result = first
      or
      result = initializer*(first.getLetStmt().getInitializer()).(VariableReadAccess).getVariable() and
      result.isImmutable()
    )
  )
}

/** The reference calculation shadows its inputs with half-nanosecond counts. */
private string operand(Function f, Expr use) {
  exists(int i |
    (
      f.getName().getText() = "phase_difference" and
      immutableOperand(use).getParameter() = f.getParam(i)
      or
      f.getName().getText() = "reference_difference" and
      exists(Call ticks |
        ticks = immutableOperand(use).getLetStmt().getInitializer() and
        ticks.getStaticTarget().getCanonicalPath() = "nevrotick_engine::relative::reference_ticks" and
        inputAt(f, ticks.getPositionalArgument(0), i)
      )
    ) and
    (
      i = 0 and result = "row"
      or
      i = 1 and result = "anchor"
    )
  )
}

/** Trace the actual argument to its tuple slot, including immutable aliases. */
private predicate tupleArgument(Call conversion, TuplePat pair, int i) {
  immutableOperand(conversion.getPositionalArgument(i)).getPat() = pair.getField(i)
}

/** Only the match whose tuple actually supplies both conversion arguments counts. */
private MatchExpr signedParts(Call conversion) {
  exists(LetStmt parts, TuplePat pair |
    parts.getEnclosingCallable() = conversion.getEnclosingCallable() and
    pair = parts.getPat() and
    result = parts.getInitializer() and
    result.getNumberOfArms() = 3 and
    tupleArgument(conversion, pair, 0) and
    tupleArgument(conversion, pair, 1)
  )
}

private string magnitude(Function f, Expr e) {
  e.getEnclosingCallable() = f and result = e.(IntegerLiteralExpr).getTextValue()
  or
  exists(MethodCallExpr op |
    e = op and
    result =
      operand(f, op.getReceiver()) + "." + method(op) + "(" +
        operand(f, op.getPositionalArgument(0)) + ")"
  )
}

private predicate difference(
  Function f, MatchExpr parts, Expr e, string role, string wanted, string got
) {
  exists(MethodCallExpr comparison |
    e = parts.getScrutinee() and
    e = comparison and
    role = "order" and
    wanted = "row.cmp(&anchor)" and
    got =
      operand(f, comparison.getReceiver()) + "." + method(comparison) + "(&" +
        operand(f, comparison.getPositionalArgument(0).(RefExpr).getExpr()) + ")"
  )
  or
  exists(MatchArm arm, TupleExpr pair |
    arm = parts.getAnArm() and
    role = arm.getPat().(PathPat).getPath().getText() and
    (
      role = "Less" and wanted = "Negative,row.abs_diff(anchor)"
      or
      role = "Equal" and wanted = "Positive,0"
      or
      role = "Greater" and wanted = "Positive,row.abs_diff(anchor)"
    ) and
    e = arm.getExpr() and
    e = pair and
    pair.getField(0).(PathExpr).getPath().getQualifier().getText() = "RationalSign" and
    got = ident(pair.getField(0)) + "," + magnitude(f, pair.getField(1))
  )
}

from Function f, Call conversion, Expr e, string kind, string role, string wanted, string got
where
  kind = ["phase", "reference"] and
  owner(f, "nevrotick-engine/src/relative.rs", "nevrotick_engine::relative::" + kind + "_difference") and
  conversion = f.getBody().getTailExpr() and
  conversion.getStaticTarget().getCanonicalPath() = "nevrotick_engine::relative::convert_seconds" and
  not exists(ReturnExpr r | r.getEnclosingCallable() = f) and
  (
    difference(f, signedParts(conversion), e, role, wanted, got)
    or
    role = "scale" and
    (
      kind = "phase" and wanted = "8589934592000000000"
      or
      kind = "reference" and wanted = "2000000000"
    ) and
    e = conversion.getPositionalArgument(2) and
    // Keep all decimal digits. These constants differ by a factor of 2^32.
    got =
      initializer*(e)
          .(ConstAccess)
          .getConst()
          .getBody()
          .(IntegerLiteralExpr)
          .getTextValue()
          .replaceAll("_", "")
  )
select kind + "-" + role, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), wanted, got
