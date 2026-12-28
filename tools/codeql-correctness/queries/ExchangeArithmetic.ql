/** Check every signed difference and reduction used by the NTP four-timestamp equations. */

import Roles

private predicate equation(string name, string wanted) {
  name = "receive_delta" and wanted = "peer_t2.checked_sub(real_t1)"
  or
  name = "transmit_delta" and wanted = "peer_t3.checked_sub(local_t4)"
  or
  name = "local_elapsed" and wanted = "local_t4.checked_sub(real_t1)"
  or
  name = "peer_elapsed" and wanted = "peer_t3.checked_sub(peer_t2)"
  or
  name = "offset_numerator" and wanted = "receive_delta.checked_add(transmit_delta)"
  or
  name = "round_trip_numerator" and wanted = "local_elapsed.checked_sub(peer_elapsed)"
}

/** Immutable copies preserve a role only if the parameter itself cannot be reassigned. */
private string timestampRole(Function f, Expr use) {
  exists(Expr root, Variable v, int i |
    root = initializer*(use) and
    v = root.(VariableReadAccess).getVariable() and
    v.isImmutable() and
    v.getParameter() = f.getParam(i) and
    (
      i = 0 and result = "real_t1" or i = 1 and result = "peer_t2"
      or i = 2 and result = "peer_t3" or i = 3 and result = "local_t4"
    )
  )
}

private string operand(Function f, Expr e) {
  exists(string role |
    role = ["receive_delta", "transmit_delta", "local_elapsed", "peer_elapsed"] and
    checkedBindingUse(f, e, role) and result = role
  )
  or
  method(e) = "ticks" and
  (
    result = timestampRole(f, e.(MethodCallExpr).getReceiver())
    or
    e.getEnclosingCallable() = f and
    not exists(timestampRole(f, e.(MethodCallExpr).getReceiver())) and result = "unverified timestamp"
  )
  or
  e instanceof PathExpr and
  // Restrict negative lookups to the owner before considering unrelated declarations.
  e.getEnclosingCallable() = f and
  not exists(string role | checkedBindingUse(f, e, role)) and result = "unverified operand"
}

from Function f, MethodCallExpr e, string name, string wanted, string got
where
  owner(f, "time-domain/src/exchange.rs", "time_domain::exchange::exchange_arithmetic") and
  equation(name, wanted) and
  e = checkedOperation(binding(f, name)) and
  got = operand(f, e.getReceiver()) + "." + method(e) + "(" + operand(f, e.getPositionalArgument(0)) + ")"
select "ntp-" + name, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
