// SPDX-License-Identifier: GPL-2.0-only
/** Preserve the signed, nearest-even nanosecond calculation and its reconstruction error. */

import Roles

private string atom(Expr e) {
  result = ident(e)
  or
  result = e.(LiteralExpr).getTextValue().replaceAll("_", "")
}

private string binary(BinaryExpr e) {
  result = atom(e.getLhs()) + e.getOperatorName() + atom(e.getRhs())
}

private string operation(MethodCallExpr op) {
  result = atom(op.getReceiver()) + "." + method(op) + "(" + atom(op.getPositionalArgument(0)) + ")"
}

/** A negative odd floor has remainder -1 in Rust, so oddness is tested against zero. */
private string nearestEven(BinaryExpr decision) {
  exists(BinaryExpr tie, BinaryExpr parity |
    tie = decision.getRhs().(ParenExpr).getExpr() and
    parity = tie.getRhs() and
    result =
      binary(decision.getLhs()) + decision.getOperatorName() + "(" + binary(tie.getLhs()) +
        tie.getOperatorName() + binary(parity.getLhs()) + parity.getOperatorName() +
        atom(parity.getRhs()) + ")"
  )
}

private predicate step(Function f, Expr e, string name, string wanted, string got) {
  e = binding(f, name) and
  (
    (
      name = "scaled" and wanted = "numerator.checked_mul(1000000000)"
      or
      name = "reconstructed" and wanted = "rounded.checked_mul(denominator)"
      or
      name = "residual" and
      wanted = "scaled.checked_sub(reconstructed)" and
      e = initializer(arg(f.getBody().getTailExpr(), 0).(TupleExpr).getField(1))
    ) and
    got = operation(checkedOperation(e))
    or
    (
      name = "floor" and wanted = "scaled.div_euclid(denominator)"
      or
      name = "remainder" and wanted = "scaled.rem_euclid(denominator)"
    ) and
    got = operation(e)
    or
    name = "halfway" and wanted = "denominator/2" and got = binary(e)
    or
    name = "round_up" and
    wanted = "remainder>halfway||(remainder==halfway&&floor%2!=0)" and
    got = nearestEven(e)
    or
    name = "rounded" and
    wanted = "round_up?floor.checked_add(1):floor" and
    exists(IfExpr branch |
      branch = e and
      binding(f, "round_up") = initializer(branch.getCondition()) and
      got =
        ident(branch.getCondition()) + "?" +
          operation(checkedOperation(branch.getThen().getTailExpr())) + ":" +
          ident(branch.getElse().(BlockExpr).getTailExpr())
    )
  )
}

from Function f, Expr e, string name, string wanted, string got
where
  owner(f, "time-domain/src/rounding.rs", "time_domain::rounding::round") and
  step(f, e, name, wanted, got)
  or
  owner(f, "time-domain/src/rounding.rs", "<time_domain::rounding::Scale>::denominator") and
  exists(MatchArm arm |
    arm = f.getBody().getTailExpr().(MatchExpr).getAnArm() and
    name = arm.getPat().(PathPat).getPath().getText() and
    (
      name = "Phase" and wanted = "1i128<<33"
      or
      name = "RoundTrip" and wanted = "1i128<<32"
    ) and
    e = arm.getExpr() and
    got = binary(e)
  )
select "rounding-" + name, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), wanted, got
