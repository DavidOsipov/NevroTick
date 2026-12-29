// SPDX-License-Identifier: GPL-2.0-only
/** Preserve observe's declared units, profile order and the three invocation-relative offsets. */

import Roles

private string binary() { result = "nevrotick_engine_nevrotick_observe" }

private predicate settings(Function f, Expr e, string rule, string wanted, string got) {
  exists(string name |
    owner(f, "nevrotick-engine/src/bin/nevrotick-observe.rs", binary() + "::" + name) and
    (
      name = "milliseconds" and
      rule = "observe-milliseconds" and
      callee(f.getBody().getTailExpr()) = "Ok" and
      e = arg(f.getBody().getTailExpr(), 0) and
      wanted = "Duration::from_millis(milliseconds)" and
      got =
        e.(CallExpr).getFunction().(PathExpr).getPath().getQualifier().getText() + "::" + callee(e) +
          "(" + ident(arg(e, 0)) + ")"
      or
      name = "clock_profile" and
      rule = "observe-profile" and
      e = f.getBody().getTailExpr().(MethodCallExpr).getReceiver() and
      callee(e) = "new" and
      wanted = "earliest,latest,allowance" and
      got = ident(arg(e, 0)) + "," + ident(arg(e, 1)) + "," + ident(arg(e, 2))
    )
  )
}

private string point(FieldExpr field) {
  ident(field.getContainer().(FieldExpr).getContainer()) = "self" and
  result = member(field.getContainer()) + "." + member(field)
}

private predicate offsets(Function f, Expr e, string rule, string wanted, string got) {
  owner(f, "nevrotick-engine/src/bin/nevrotick_observe/adjustment_observation.rs",
    "<" + binary() + "::adjustment_observation::AdjustmentObservation>::ordered_offsets") and
  exists(int i, string label, MethodCallExpr unit, MethodCallExpr elapsed |
    (
      i = 0 and label = "before.end"
      or
      i = 1 and label = "after.start"
      or
      i = 2 and label = "after.end"
    ) and
    rule = "observe-offset-" + i.toString() and
    callee(f.getBody().getTailExpr()) = "Some" and
    unit = arg(f.getBody().getTailExpr(), 0).(ArrayExpr).getExpr(i) and
    e = unit and
    elapsed = unit.getReceiver().(TryExpr).getExpr() and
    wanted = label + ".checked_duration_since(before.start).as_nanos" and
    got =
      point(elapsed.getReceiver()) + "." + method(elapsed) + "(" +
        point(initializer(elapsed.getPositionalArgument(0))) + ")." + method(unit)
  )
}

from Function f, Expr e, string rule, string wanted, string got
where settings(f, e, rule, wanted, got) or offsets(f, e, rule, wanted, got)
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
