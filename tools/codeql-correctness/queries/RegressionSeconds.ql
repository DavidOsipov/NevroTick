// SPDX-License-Identifier: GPL-2.0-only
/** Check the two integer nanosecond conversions and the Q33 phase conversion. */

import Roles

private predicate conversion(Function f, CallExpr call, string rule, string wanted) {
  (
    owner(f, "time-core/src/regression/normalization.rs",
      "time_core::regression::normalization::relative_seconds") and
    rule = "relative" and
    wanted = "SecondsDivide(Time,1000000000.0)"
    or
    owner(f, "time-core/src/regression/normalization.rs",
      "time_core::regression::normalization::phase_seconds") and
    rule = "phase" and
    wanted = "SecondsDivide(Phase,8589934592.0)"
  ) and
  call = binding(f, "seconds").(TryExpr).getExpr()
  or
  owner(f, "time-core/src/regression/projection.rs",
    "time_core::regression::projection::elapsed_seconds") and
  call = f.getBody().getTailExpr().(MethodCallExpr).getReceiver() and
  rule = "elapsed" and
  wanted = "SecondsDivide(Time,1000000000.0)"
}

from Function f, CallExpr call, string rule, string wanted, string got
where
  conversion(f, call, rule, wanted) and
  callee(call) = "normalization_arithmetic" and
  initializer+(arg(call, 0)) = binding(f, "exact") and
  arg(call, 2).(PathExpr).getPath().getQualifier().getText() = "NormalizationComponent" and
  arg(call, 3).(PathExpr).getPath().getQualifier().getText() = "NormalizationStep" and
  got =
    ident(arg(call, 3)) + "(" + ident(arg(call, 2)) + "," +
      arg(call, 1).(LiteralExpr).getTextValue().replaceAll("_", "") + ")"
select "regression-seconds-" + rule, call.getLocation().getFile().getRelativePath(),
  call.getLocation().getStartLine(), call.getLocation().getStartColumn(), wanted, got
