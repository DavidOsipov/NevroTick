// SPDX-License-Identifier: GPL-2.0-only
/** Series elapsed time uses the execution origin. Acquisition midpoints use the session chart. */

import Roles

private string nestedField(FieldExpr e) {
  result =
    ident(e.getContainer().(FieldExpr).getContainer()) + "." + member(e.getContainer()) + "." +
      member(e)
}

private predicate elapsed(Function f, Expr e, string rule, string wanted, string got) {
  exists(string name |
    owner(f, "nevrotick-engine/src/series.rs", "<nevrotick_engine::series::SeriesReport>::" + name) and
    (
      name = "complete_at" and
      rule = "series-elapsed" and
      wanted = "observed.checked_duration_since(self.context.origin)" and
      exists(MethodCallExpr op |
        op = binding(f, "elapsed") and
        e = op and
        got =
          ident(op.getReceiver()) + "." + method(op) + "(" +
            nestedField(op.getPositionalArgument(0)) + ")"
      )
      or
      exists(MatchArm arm, MethodCallExpr read |
        arm = f.getBody().getTailExpr().(MatchExpr).getMatchArmList().getAnArm() and
        (
          name = "done_elapsed_ns" and read = arm.getExpr()
          or
          name = "checked_done_elapsed_ns" and
          arm.getPat().(TupleStructPat).getPath().getText() = "Ordered" and
          callee(arm.getExpr()) = "Some" and
          read = arg(arm.getExpr(), 0)
        ) and
        rule = "series-" + name and
        e = read and
        wanted = "elapsed.as_nanos" and
        got = ident(read.getReceiver()) + "." + method(read)
      )
    )
  )
}

/** Require both endpoints to come from the same original facts used by the returned view. */
private predicate chart(Function f, Expr e, string rule, string wanted, string got) {
  owner(f, "nevrotick-engine/src/session.rs",
    "<nevrotick_engine::session::AcquisitionReport>::reference_at") and
  exists(StructExpr view, MethodCallExpr mapped, CallExpr midpoint |
    view = arg(f.getBody().getTailExpr(), 0) and
    mapped = initializer(view.getFieldExpr("midpoint").getExpr()).(TryExpr).getExpr() and
    method(mapped) = "map_err" and
    midpoint = mapped.getReceiver() and
    callee(midpoint) = "reference_from_instants" and
    (
      rule = "chart-origin" and
      e = arg(midpoint, 0) and
      wanted = "self.chart.origin" and
      got = nestedField(e)
      or
      exists(int i, MethodCallExpr reading, MethodCallExpr point |
        (
          i = 1 and rule = "chart-send" and wanted = "send_before.monotonic"
          or
          i = 2 and rule = "chart-read" and wanted = "read_return.monotonic"
        ) and
        reading = arg(midpoint, i) and
        point = reading.getReceiver() and
        e = reading and
        checkedBindingUse(f, point.getReceiver(), "facts") and
        checkedBindingUse(f, view.getFieldExpr("facts").getExpr(), "facts") and
        got = method(point) + "." + method(reading)
      )
    )
  )
}

from Function f, Expr e, string rule, string wanted, string got
where elapsed(f, e, rule, wanted, got) or chart(f, e, rule, wanted, got)
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
