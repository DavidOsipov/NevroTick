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

private string operand(Expr e) {
  result = ident(e)
  or
  method(e) = "ticks" and result = ident(e.(MethodCallExpr).getReceiver())
}

from Function f, MethodCallExpr e, string name, string wanted, string got
where
  owner(f, "time-domain/src/exchange.rs", "time_domain::exchange::exchange_arithmetic") and
  equation(name, wanted) and
  e = checkedOperation(binding(f, name)) and
  got = operand(e.getReceiver()) + "." + method(e) + "(" + operand(e.getPositionalArgument(0)) + ")"
select "ntp-" + name, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
