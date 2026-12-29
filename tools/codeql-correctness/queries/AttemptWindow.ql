// SPDX-License-Identifier: GPL-2.0-only
/** Check bounded request windows and the actual cutoff published to the attempt. */

import Roles

private predicate progress(Function f, string name) {
  f.getName().getText() = name and
  f.getLocation().getFile().getRelativePath() =
    ["", "healthy/", "faulty/"] + "crates/nevrotick-engine/src/address_round/progress.rs"
}

private string point(Function f, Expr e) {
  progress(f, "claim_next") and
  e.getEnclosingCallable() = f and
  (
    exists(immutableVariable(e).getParameter()) and result = ident(e)
    or
    result = ident(e.(FieldExpr).getContainer()) + "." + member(e)
    or
    checkedBindingUse(f, e, "cutoff") and result = "cutoff"
  )
}

private string allowance(FieldExpr e) {
  result =
    ident(e.getContainer().(FieldExpr).getContainer()) + "." + member(e.getContainer()) + "." +
      member(e)
}

/** At the whole-round deadline no time remains. Compute deadline minus the original reading. */
private predicate remainingTime(Function f, Expr e, string name, string wanted, string got) {
  exists(IfExpr branch, BinaryExpr stop, BinaryExpr late, BinaryExpr exhausted |
    branch.getEnclosingCallable() = f and
    stop = branch.getCondition() and
    late = stop.getLhs() and
    exhausted = stop.getRhs() and
    exhausted.getOperatorName() = "==" and
    member(arg(exhausted.getLhs(), 0)) = "next" and
    method(exhausted.getRhs()) = "len" and
    member(exhausted.getRhs().(MethodCallExpr).getReceiver()) = "peers" and
    e = late and
    name = "deadline" and
    wanted = "now>=self.deadline||exhausted" and
    got =
      point(f, late.getLhs()) + late.getOperatorName() + point(f, late.getRhs()) +
        stop.getOperatorName() + "exhausted"
  )
  or
  exists(MethodCallExpr elapsed |
    elapsed = checkedOperation(binding(f, "remaining")) and
    e = elapsed and
    name = "remaining" and
    wanted = "self.deadline.checked_duration_since(now)" and
    got =
      point(f, elapsed.getReceiver()) + "." + method(elapsed) + "(" +
        point(f, elapsed.getPositionalArgument(0)) + ")"
  )
}

/** Add the smaller of the request allowance and the actual remaining duration to the reading. */
private predicate cutoffTime(Function f, Expr e, string name, string wanted, string got) {
  exists(MethodCallExpr cutoff, MethodCallExpr limit |
    cutoff = checkedOperation(binding(f, "cutoff")) and
    limit = cutoff.getPositionalArgument(0) and
    checkedBindingUse(f, limit.getPositionalArgument(0), "remaining") and
    (
      e = limit and
      name = "allowance" and
      wanted = "self.config.request_timeout.min(remaining)" and
      got = allowance(limit.getReceiver()) + "." + method(limit) + "(remaining)"
      or
      e = cutoff and
      name = "cutoff" and
      wanted = "now.checked_add(allowance)" and
      got = point(f, cutoff.getReceiver()) + "." + method(cutoff) + "(allowance)"
    )
  )
}

/** Shortening is strict. Equal allowances mean the full requested time was granted. */
private predicate windowFields(Function f, Expr e, string name, string wanted, string got) {
  exists(StructExpr window |
    window = binding(f, "window") and
    window.getPath().getText() = "AddressAttemptWindow" and
    (
      e = window.getFieldExpr("claimed_at").getExpr() and
      name = "origin" and
      wanted = "now" and
      got = point(f, e)
      or
      exists(BinaryExpr shortened |
        shortened = window.getFieldExpr("shortened_by_round").getExpr() and
        e = shortened and
        checkedBindingUse(f, shortened.getLhs(), "remaining") and
        name = "shortened" and
        wanted = "remaining<self.config.request_timeout" and
        got = "remaining" + shortened.getOperatorName() + allowance(shortened.getRhs())
      )
    )
  )
}

from Function f, Expr e, string name, string wanted, string got
where
  progress(f, "claim_next") and
  (
    remainingTime(f, e, name, wanted, got)
    or
    cutoffTime(f, e, name, wanted, got)
    or
    windowFields(f, e, name, wanted, got)
  )
  or
  progress(f, "parts") and
  exists(MethodCallExpr read, FieldExpr field |
    read = f.getBody().getTailExpr().(TupleExpr).getField(2) and
    e = read and
    field = read.getReceiver() and
    name = "endpoint" and
    wanted = "self.window.cutoff()" and
    got = ident(field.getContainer()) + "." + member(field) + "." + method(read) + "()"
  )
select "attempt-" + name, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), wanted, got
