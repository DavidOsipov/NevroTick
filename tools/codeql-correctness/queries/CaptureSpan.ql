/** Preserve the full elapsed bracket. Cross the end readings and keep lower first. */

import Roles

private string point(Expr e) { result = member(e.(FieldExpr).getContainer()) + "." + member(e) }

from Function f, Expr e, string rule, string wanted, string got
where
  owner(f, "nevrotick-engine/src/measurement.rs",
    "<nevrotick_engine::measurement::ApplicationCaptureSpan>::elapsed_durations") and
  (
    exists(string bound, MethodCallExpr op |
      (
        bound = "lower" and wanted = "last.mono.checked_duration_since(first.mono_after)"
        or
        bound = "upper" and wanted = "last.mono_after.checked_duration_since(first.mono)"
      ) and
      rule = "elapsed-" + bound and
      op = checkedOperation(binding(f, bound)) and
      e = op and
      got =
        point(op.getReceiver()) + "." + method(op) + "(" + point(op.getPositionalArgument(0)) + ")"
    )
    or
    e = arg(f.getBody().getTailExpr(), 0) and
    rule = "elapsed-order" and
    wanted = "lower,upper" and
    got = ident(e.(ArrayExpr).getExpr(0)) + "," + ident(e.(ArrayExpr).getExpr(1))
  )
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
