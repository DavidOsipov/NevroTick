// SPDX-License-Identifier: GPL-2.0-only
/** Check epoch translation, fractional Q32 units and rounding in the returned date window. */

import Roles

private string digits(Expr e) { result = e.(LiteralExpr).getTextValue().replaceAll("_", "") }

private predicate scales(Function f, Expr e, string name, string wanted, string got) {
  exists(Const c |
    c.getLocation().getFile() = f.getLocation().getFile() and
    e = c.getBody() and
    (
      c.getName().getText() = "RATE_DENOMINATOR" and
      name = "rate" and
      wanted = "1000000000" and
      got = digits(e)
      or
      c.getName().getText() = "SCALED_SECOND" and
      name = "second" and
      wanted = "RATE_DENOMINATOR*1000000000" and
      got =
        ident(e.(BinaryExpr).getLhs()) + e.(BinaryExpr).getOperatorName() +
          digits(e.(BinaryExpr).getRhs())
    )
  )
}

/** Follow immutable copies back to the specified computation, including at the final sum. */
private string origin(Function f, Expr use) {
  inputAt(f, use, 0) and result = "scaled"
  or
  result = ["unix_seconds", "fraction", "whole_ticks", "floor", "ceil"] and
  binding(f, result) = initializer+(use)
}

private Expr converted(Expr value, string target) {
  exists(MethodCallExpr mapped, CallExpr call |
    mapped = value.(TryExpr).getExpr() and
    method(mapped) = "map_err" and
    call = mapped.getReceiver() and
    callee(call) = "try_from" and
    call.getFunction().(PathExpr).getPath().getQualifier().getText() = target and
    result = arg(call, 0)
  )
}

private predicate quotient(Function f, Expr e, string name, string wanted, string got) {
  exists(BinaryExpr op |
    (
      name = "unix_seconds" and
      wanted = "scaled/SCALED_SECOND" and
      op = converted(binding(f, name), "u64")
      or
      name = "floor" and
      wanted = "fraction/SCALED_SECOND" and
      op = converted(binding(f, name), "i128")
    ) and
    e = op and
    got = origin(f, op.getLhs()) + op.getOperatorName() + ident(op.getRhs())
  )
  or
  exists(MethodCallExpr round |
    name = "ceil" and
    wanted = "fraction.div_ceil(SCALED_SECOND)" and
    round = converted(binding(f, name), "i128") and
    e = round and
    got =
      origin(f, round.getReceiver()) + "." + method(round) + "(" +
        ident(round.getPositionalArgument(0)) + ")"
  )
}

private predicate shift(Function f, Expr e, string name, string wanted, string got) {
  exists(BinaryExpr outer, BinaryExpr inner, string lhs |
    outer = binding(f, name) and
    e = outer and
    inner = outer.getLhs().(ParenExpr).getExpr() and
    (
      name = "whole_ticks" and
      wanted = "(unix_seconds+NTP_UNIX_OFFSET_SECONDS)<<32" and
      callee(inner.getLhs()) = "from" and
      inner.getLhs().(CallExpr).getFunction().(PathExpr).getPath().getQualifier().getText() = "i128" and
      lhs = origin(f, arg(inner.getLhs(), 0))
      or
      name = "fraction" and
      wanted = "(scaled%SCALED_SECOND)<<32" and
      lhs = origin(f, inner.getLhs())
    ) and
    got =
      "(" + lhs + inner.getOperatorName() + ident(inner.getRhs()) + ")" + outer.getOperatorName() +
        digits(outer.getRhs())
  )
}

private predicate returned(Function f, Expr e, string name, string wanted, string got) {
  exists(int index, BinaryExpr addition |
    callee(f.getBody().getTailExpr()) = "Ok" and
    addition = arg(f.getBody().getTailExpr(), 0).(TupleExpr).getField(index) and
    e = addition and
    (
      index = 0 and name = "lower" and wanted = "whole_ticks+floor"
      or
      index = 1 and name = "upper" and wanted = "whole_ticks+ceil"
    ) and
    got = origin(f, addition.getLhs()) + addition.getOperatorName() + origin(f, addition.getRhs())
  )
}

/** Recover both the original endpoint and the chosen tuple position at EraWindow::new. */
private predicate window(Function f, Expr e, string name, string wanted, string got) {
  owner(f, "nevrotick-engine/src/roughtime/interval.rs",
    "<nevrotick_engine::roughtime::interval::ExactInterval>::ntp_window") and
  exists(CallExpr windowCall, LetStmt pair, CallExpr endpoint, int slot, string rounding |
    windowCall = f.getBody().getTailExpr().(MethodCallExpr).getReceiver() and
    callee(windowCall) = "new" and
    windowCall.getFunction().(PathExpr).getPath().getQualifier().getText() = "EraWindow" and
    (
      e = arg(windowCall, 0) and name = "window-start" and wanted = "self.lower.floor"
      or
      e = arg(windowCall, 1) and name = "window-end" and wanted = "self.upper.ceil"
    ) and
    pair.getEnclosingCallable() = f and
    immutableVariable(e).getPat() = pair.getPat().(TuplePat).getField(slot) and
    endpoint = pair.getInitializer().(TryExpr).getExpr() and
    callee(endpoint) = "ntp_endpoint" and
    (
      slot = 0 and rounding = "floor"
      or
      slot = 1 and rounding = "ceil"
    ) and
    got =
      ident(arg(endpoint, 0).(FieldExpr).getContainer()) + "." + member(arg(endpoint, 0)) + "." +
        rounding
  )
}

from Function f, Expr e, string name, string wanted, string got
where
  owner(f, "nevrotick-engine/src/roughtime/interval.rs",
    "nevrotick_engine::roughtime::interval::ntp_endpoint") and
  (
    scales(f, e, name, wanted, got) or
    quotient(f, e, name, wanted, got) or
    shift(f, e, name, wanted, got) or
    returned(f, e, name, wanted, got)
  )
  or
  window(f, e, name, wanted, got)
select "endpoint-" + name, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), wanted, got
