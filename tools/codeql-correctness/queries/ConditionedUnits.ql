/** Trace each published physical estimate to its normalized input and power-of-two scale. */

import Roles

private predicate output(string field, string wanted) {
  field = "phase_correction_seconds" and wanted = "Phase(intercept,phase)"
  or
  field = "frequency_ratio" and wanted = "Rate(rate,phase.checked_sub(time))"
  or
  field = "weighted_seconds_squared" and wanted = "Sse(weighted_sse,phase.checked_mul(2))"
}

/** Coefficient roles come from the producer's tuple positions, independent of the local names. */
private string estimate(Function f, Expr e) {
  exists(LetStmt pair, int i |
    pair.getEnclosingCallable() = f and
    callee(pair.getInitializer().(TryExpr).getExpr()) = "prepare_coefficients" and
    immutableVariable(e).getPat() = pair.getPat().(TuplePat).getField(i) and
    (
      i = 0 and result = "intercept"
      or
      i = 1 and result = "rate"
    )
  )
  or
  e.getEnclosingCallable() = f and
  callee(initializer+(e).(TryExpr).getExpr()) = "prepare_residual_sum" and
  result = "weighted_sse"
}

/** Read powers from the parent of the supplied suffix, including immutable copies. */
private string scale(Function f, Expr e) {
  exists(MethodCallExpr getter, MethodCallExpr parent |
    getter = initializer*(e) and
    parent = getter.getReceiver() and
    method(parent) = "parent" and
    immutableVariable(parent.getReceiver()).getParameter() = f.getParam(0) and
    (
      method(getter) = "phase_scale_exponent" and result = "phase"
      or
      method(getter) = "time_scale_exponent" and result = "time"
    )
  )
}

private string exponent(Function f, Expr e) {
  result = scale(f, e)
  or
  exists(MethodCallExpr op, Expr rhs, string value |
    op = checkedOperation(initializer*(e)) and
    rhs = op.getPositionalArgument(0) and
    (value = scale(f, rhs) or value = rhs.(LiteralExpr).getTextValue()) and
    result = scale(f, op.getReceiver()) + "." + method(op) + "(" + value + ")"
  )
}

/** Start at the returned field so an unused, correctly scaled local cannot satisfy the check. */
private string lifted(Function f, Expr e) {
  exists(StructExpr wrapper, CallExpr lift |
    wrapper = initializer*(e) and
    lift = wrapper.getFieldExpr("enclosed").getExpr().(TryExpr).getExpr() and
    callee(lift) = "lift_estimate" and
    arg(lift, 1).(PathExpr).getPath().getQualifier().getText() = "LiftRole" and
    result =
      ident(arg(lift, 1)) + "(" + estimate(f, arg(lift, 0)) + "," + exponent(f, arg(lift, 2)) + ")"
  )
}

from Function f, Expr e, string field, string wanted, string got
where
  owner(f, "time-core/src/conditioned_fit.rs", "time_core::conditioned_fit::fit_conditioned_suffix") and
  output(field, wanted) and
  callee(f.getBody().getTailExpr()) = "Ok" and
  e = arg(f.getBody().getTailExpr(), 0).(StructExpr).getFieldExpr(field).getExpr() and
  (
    if exists(ReturnExpr r | r.getEnclosingCallable() = f and not callee(r.getExpr()) = "Err")
    then got = "additional return requires review"
    else
      if exists(lifted(f, e))
      then got = lifted(f, e)
      else got = "unverified lift"
  )
select "lift-" + field, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
