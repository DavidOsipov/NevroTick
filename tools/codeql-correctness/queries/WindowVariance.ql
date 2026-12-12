/** Sorting is for median computation only. Keep weights attached to the original observations. */

import Roles

from Function f, MethodCallExpr e, string rule, string wanted, string got
where
  owner(f, "time-core/src/window_variance.rs",
    "<time_core::window_variance::WindowVarianceDivisors>::derive") and
  e.getEnclosingCallable() = f and
  (
    method(e) = "zip" and
    ident(e.getReceiver().(MethodCallExpr).getReceiver()) = "divisors" and
    rule = "divisor-order" and
    wanted = "peer_distances_seconds" and
    got = ident(e.getPositionalArgument(0))
    or
    e = binding(f, "spread") and
    rule = "spread-floor" and
    wanted = "local_precision_seconds.max(raw_spread.min(minimum))" and
    exists(MethodCallExpr nested |
      nested = e.getPositionalArgument(0) and
      got =
        ident(e.getReceiver()) + "." + method(e) + "(" + ident(nested.getReceiver()) + "." +
          method(nested) + "(" + ident(nested.getPositionalArgument(0)) + "))"
    )
  )
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
