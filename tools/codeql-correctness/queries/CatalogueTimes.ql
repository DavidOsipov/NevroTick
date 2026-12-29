// SPDX-License-Identifier: GPL-2.0-only
/** Verify the event origins and units used to report clock corrections. */

import Roles

private predicate observation(Function f, string name) {
  name = ["delivery_time", "accounting"] and
  owner(f, "nevrotick-engine/src/nts_ke_experiment/managed_preview/catalogue.rs",
    "<nevrotick_engine::nts_ke_experiment::managed_preview::catalogue::ProtectedOperatorObservation>::"
      + name)
}

/** The publication sample, acknowledgement and effective end are distinct clock readings. */
private string point(Expr e) {
  result = ident(e)
  or
  result = "*" + ident(e.(DerefExpr).getExpr())
  or
  result = ident(e.(FieldExpr).getContainer()) + "." + member(e)
}

private string comparison(BinaryExpr op) {
  result = point(op.getLhs()) + op.getOperatorName() + point(op.getRhs())
}

private string window(BinaryExpr op) {
  result = comparison(op.getLhs()) + op.getOperatorName() + comparison(op.getRhs())
}

private MethodCallExpr converted(Expr e) {
  exists(MethodCallExpr conversion |
    conversion = e.(TryExpr).getExpr() and
    method(conversion) = "ok" and
    result = conversion.getReceiver() and
    result.getArgList().getNumberOfArgs() = 1
  )
}

private string difference(MethodCallExpr call) {
  result =
    point(call.getReceiver()) + "." + method(call) + "(" + point(call.getPositionalArgument(0)) +
      ")"
}

/** An input is usable right at either endpoint of the original interval. */
private predicate delivery(Function f, Expr e, string rule, string wanted, string got) {
  observation(f, "delivery_time") and
  (
    e = converted(binding(f, "at")) and
    rule = "delivery-sample" and
    wanted = "first.comparison_time(sampled)" and
    got = difference(e)
    or
    exists(IfExpr check |
      check.getEnclosingCallable() = f and
      e = check.getCondition() and
      rule = "delivery-window" and
      wanted = "sampled<self.checked||at>self.input_cutoff" and
      got = window(e)
    )
  )
}

/** A movement can end before the acknowledgement. Compute both ages at publication. */
private predicate ages(Function f, Expr e, string rule, string wanted, string got) {
  observation(f, "accounting") and
  (
    e = f.getBody().getTailExpr().(MatchExpr).getMatchArmList().getAnArm().getGuard().getCondition() and
    rule = "receipt-order" and
    wanted = "*observed_at>=self.closing" and
    got = comparison(e)
    or
    e = converted(binding(f, "receipt_age")) and
    rule = "receipt-age" and
    wanted = "at.duration_since(*observed_at)" and
    got = difference(e)
    or
    exists(MatchExpr movement, MatchArm arm, MethodCallExpr endTime |
      movement = binding(f, "movement_age") and
      endTime = movement.getScrutinee() and
      ident(endTime.getReceiver()) = "receipt" and
      method(endTime) = "ended_at" and
      arm = movement.getMatchArmList().getAnArm() and
      arm.hasGuard() and
      (
        e = arm.getGuard().getCondition() and
        rule = "movement-order" and
        wanted = "end>=self.closing&&end<=*observed_at" and
        got = window(e)
        or
        exists(Expr wrapped |
          wrapped = arm.getExpr().(BlockExpr).getTailExpr() and
          callee(wrapped) = "Some" and
          e = converted(arg(wrapped, 0)) and
          rule = "movement-age" and
          wanted = "at.duration_since(end)" and
          got = difference(e)
        )
      )
    )
  )
}

/** Apply the elapsed duration once, on the monotonic chart captured at the close. */
private predicate movementTime(Function f, Expr e, string rule, string wanted, string got) {
  owner(f, "nevrotick-engine/src/nts_ke_experiment/managed_preview/catalogue.rs",
    "<nevrotick_engine::nts_ke_experiment::managed_preview::catalogue::CatalogueMovement>::confirmed") and
  (
    e = converted(binding(f, "elapsed")) and
    rule = "movement-elapsed" and
    wanted = "observed_at.duration_since(report.closing)" and
    got = difference(e)
    or
    exists(MethodCallExpr shift |
      shift = binding(f, "received").(TryExpr).getExpr() and
      shift.getArgList().getNumberOfArgs() = 1 and
      (
        e = shift and
        rule = "movement-origin" and
        wanted = "report.checked.checked_add" and
        got = point(shift.getReceiver()) + "." + method(shift)
        or
        exists(CallExpr duration, MethodCallExpr read, Path constructor |
          duration = shift.getPositionalArgument(0) and
          constructor = duration.getFunction().(PathExpr).getPath() and
          read = arg(duration, 0) and
          binding(f, "elapsed") = initializer+(read.getReceiver()) and
          e = duration and
          rule = "movement-scale" and
          wanted = "Duration::from_nanos(elapsed.nanoseconds())" and
          got =
            constructor.getQualifier().getText() + "::" + callee(duration) + "(elapsed." +
              method(read) + "())"
        )
      )
    )
  )
}

from Function f, Expr e, string rule, string wanted, string got
where
  delivery(f, e, rule, wanted, got)
  or
  ages(f, e, rule, wanted, got)
  or
  movementTime(f, e, rule, wanted, got)
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
