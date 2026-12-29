// SPDX-License-Identifier: GPL-2.0-only
/** Check residual and distance equations against the primitive selected for each step. */

import Roles

/** Join each call to its own enum's operation table in the same source or control file. */
private string stepOperation(Function f, CallExpr call) {
  call.getEnclosingCallable() = f and
  exists(Function mapping, string stepType, MatchArm arm, PathPat pattern |
    (
      callee(call) = "residual_arithmetic" and
      stepType = "ResidualStep" and
      mapping.getCanonicalPath() = "<time_core::regression::residuals::ResidualStep>::operation"
      or
      callee(call) = "projection_arithmetic" and
      stepType = "FixtureProjectionStep" and
      mapping.getCanonicalPath() =
        "<time_core::regression::projection::FixtureProjectionStep>::operation"
    ) and
    mapping.getLocation().getFile() = f.getLocation().getFile() and
    arg(call, 2).(PathExpr).getPath().getQualifier().getText() = stepType and
    arm = mapping.getBody().getTailExpr().(MatchExpr).getAnArm() and
    (pattern = arm.getPat() or pattern = arm.getPat().(OrPat).getAPat()) and
    pattern.getPath().getText() = ident(arg(call, 2)) and
    arm.getExpr().(PathExpr).getPath().getQualifier().getText() = "ArithmeticOperation" and
    result = ident(arm.getExpr())
  )
}

private predicate equation(Function f, string name, string wanted) {
  owner(f, "time-core/src/regression/residuals.rs",
    "time_core::regression::residuals::checked_residual") and
  (
    name = "phase_difference" and wanted = "Subtract(point.phase_seconds,line.phase_seconds)"
    or
    name = "trend" and
    wanted = "Multiply(line.phase_rate_seconds_per_second,point.relative_seconds)"
    or
    name = "residual" and wanted = "Subtract(phase_difference,trend)"
  )
  or
  owner(f, "time-core/src/regression/residuals.rs", "time_core::regression::residuals::weighted_sse") and
  (
    name = "square" and wanted = "Multiply(residual,residual)"
    or
    name = "weighted" and wanted = "Divide(square,point.variance_divisor)"
    or
    name = "accumulate" and wanted = "Add(sum,weighted)"
  )
  or
  owner(f, "time-core/src/regression/residuals.rs",
    "time_core::regression::residuals::finish_statistics") and
  name = "residual_scale" and
  wanted = "Divide(weighted_sse,degrees)"
  or
  owner(f, "time-core/src/regression/projection.rs",
    "<time_core::regression::projection::FixtureProjectionTerms>::aged_distance") and
  (
    name = "base" and wanted = "Add(self.half_delay_seconds,self.dispersion_seconds)"
    or
    name = "growth_seconds" and
    wanted = "Multiply(anchor_elapsed_seconds,self.skew_seconds_per_second)"
    or
    name = "distance_seconds" and wanted = "Add(base,growth_seconds)"
  )
}

/** Follow the same running total from positive zero to the returned weighted SSE. */
private CallExpr calculation(Function f, string name) {
  name = "residual" and result = f.getBody().getTailExpr()
  or
  name = "accumulate" and
  exists(AssignmentExpr update, Variable total |
    callee(f.getBody().getTailExpr()) = "Ok" and
    total = arg(f.getBody().getTailExpr(), 0).(VariableReadAccess).getVariable() and
    total.getLetStmt().getInitializer() = binding(f, "sum") and
    binding(f, "sum").(LiteralExpr).getTextValue() = "0.0" and
    update.getLhs().(VariableWriteAccess).getVariable() = total and
    result = update.getRhs().(TryExpr).getExpr()
  )
  or
  not name = ["residual", "accumulate"] and
  result = binding(f, name).(TryExpr).getExpr()
}

private string operand(Function f, Expr e) {
  e.getEnclosingCallable() = f and
  (
    result = ident(e.(FieldExpr).getContainer()) + "." + member(e)
    or
    result = ident(e) and result = ["sum", "weighted_sse", "anchor_elapsed_seconds"]
    or
    result =
      [
        "phase_difference", "trend", "residual", "square", "weighted", "degrees", "count", "base",
        "growth_seconds"
      ] and
    binding(f, result) = initializer+(e)
  )
}

from Function f, Expr e, string name, string wanted, string got
where
  equation(f, name, wanted) and
  exists(CallExpr call |
    call = calculation(f, name) and
    e = call and
    got =
      stepOperation(f, call) + "(" + operand(f, arg(call, 0)) + "," + operand(f, arg(call, 1)) + ")"
  )
  or
  owner(f, "time-core/src/regression/residuals.rs",
    "time_core::regression::residuals::finish_statistics") and
  exists(MethodCallExpr op |
    op = checkedOperation(binding(f, "degrees_of_freedom")) and
    e = op and
    name = "degrees" and
    wanted = "sample_count.checked_sub(2)" and
    got =
      ident(op.getReceiver()) + "." + method(op) + "(" +
        op.getPositionalArgument(0).(LiteralExpr).getTextValue() + ")"
  )
select "regression-" + name, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), wanted, got
