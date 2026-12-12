/** Track the receive and transmit origins through local bindings to the four-argument consumer. */

import Roles

private string part(Expr e) {
  result = method(initializer(e.(MethodCallExpr).getReceiver())) + "." + method(e)
}

private predicate timestamp(Expr e, string rule, string wanted, string got) {
  exists(CallExpr call, int i |
    callee(call) = "exchange_arithmetic" and
    e = arg(call, i) and
    (
      i = 0 and rule = "t1" and wanted = "saved_real_t1" and got = member(e)
      or
      i = 3 and rule = "t4" and wanted = "local_t4" and got = method(e)
      or
      exists(CallExpr unfold, MethodCallExpr mapped, string origin |
        (
          i = 1 and rule = "t2" and origin = "receive"
          or
          i = 2 and rule = "t3" and origin = "transmit"
        ) and
        mapped = initializer(e).(TryExpr).getExpr() and
        method(mapped) = "map_err" and
        unfold = mapped.getReceiver() and
        callee(unfold) = "unfold_ntp" and
        wanted =
          origin + "_timestamp.seconds " + origin + "_timestamp.fraction " + origin + "_window" and
        got =
          part(arg(unfold, 0)) + " " + part(arg(unfold, 1)) + " " +
            method(arg(unfold, 2).(RefExpr).getExpr())
      )
    )
  )
}

from Function f, Expr e, string rule, string wanted, string got
where
  owner(f, "ntp-exchange/src/association.rs",
    "<ntp_exchange::association::PendingRequest>::stage_event") and
  e.getEnclosingCallable() = f and
  timestamp(e, rule, wanted, got)
select "exchange-" + rule, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), wanted, got
