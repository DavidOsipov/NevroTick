/** Check the centered covariance reduction and the conversion to a physical affine line. */

import Roles

private predicate equation(string functionName, string name, string wanted) {
  functionName = "response_covariance" and
  (
    name = "q" and wanted = "Divide(1.0,point.variance_divisor)"
    or
    name = "z" and wanted = "Divide(point.relative_seconds,geometry.span)"
    or
    name = "delta_z" and wanted = "Subtract(z,geometry.mean_z)"
    or
    name = "delta_y" and wanted = "Subtract(point.phase_seconds,mean_y)"
    or
    name = "weighted_delta" and wanted = "Multiply(q,delta_z)"
    or
    name = "term" and wanted = "Multiply(weighted_delta,delta_y)"
    or
    name = "accumulate" and wanted = "Add(covariance,term)"
  )
  or
  functionName = "line_from_response" and
  (
    name = "scaled_rate" and wanted = "Divide(covariance,geometry.centered_z_square)"
    or
    name = "shift" and wanted = "Multiply(scaled_rate,geometry.mean_z)"
    or
    name = "phase" and wanted = "Subtract(mean_y,shift)"
    or
    name = "rate" and wanted = "Divide(scaled_rate,geometry.span)"
  )
}

/** The updated scalar must be the zero-initialized accumulator returned by the function. */
private Variable accumulator(Function f) {
  callee(f.getBody().getTailExpr()) = "Ok" and
  result = arg(f.getBody().getTailExpr(), 0).(VariableReadAccess).getVariable() and
  result.getLetStmt().getInitializer() = binding(f, "covariance") and
  result.getLetStmt().getInitializer().(LiteralExpr).getTextValue() = "0.0"
}

private Expr computation(Function f, string name) {
  name != "accumulate" and result = binding(f, name)
  or
  name = "accumulate" and
  exists(AssignmentExpr update |
    update.getLhs().(VariableWriteAccess).getVariable() = accumulator(f) and
    result = update.getRhs()
  )
}

/** Both functions receive geometry and the phase mean in the same argument slots. */
private string sourceRole(Function f, Expr e) {
  e.getEnclosingCallable() = f and result = e.(LiteralExpr).getTextValue()
  or
  immutableVariable(e).getParameter() = f.getParam(2) and result = "mean_y"
  or
  (
    immutableVariable(e).getParameter() = f.getParam(3) or
    e.(VariableReadAccess).getVariable() = accumulator(f)
  ) and
  result = "covariance"
  or
  exists(FieldExpr field, Variable base |
    field = initializer*(e) and
    base = immutableVariable(field.getContainer()) and
    (
      base.getParameter() = f.getParam(1) and result = "geometry." + member(field)
      or
      exists(ForExpr loop |
        base.getPat() = loop.getPat() and
        member(loop.getIterable()) = "values" and
        immutableVariable(loop.getIterable().(FieldExpr).getContainer()).getParameter() =
          f.getParam(0)
      ) and
      result = "point." + member(field)
    )
  )
  or
  result = ["q", "z", "delta_z", "delta_y", "weighted_delta", "term", "scaled_rate", "shift"] and
  binding(f, result) = initializer+(e)
}

private string operand(Expr e) {
  exists(Function f |
    e.getEnclosingCallable() = f and
    (if exists(sourceRole(f, e)) then result = sourceRole(f, e) else result = "unverified")
  )
}

/** A correct addition is insufficient if a separate assignment replaces the running total. */
private predicate multipleWrites(Function f) {
  count(AssignmentOperation write | write.getLhs().(VariableAccess).getVariable() = accumulator(f)) >
    1
}

from Function f, string functionName, string name, CallExpr call, string wanted, string got
where
  equation(functionName, name, wanted) and
  owner(f, "time-core/src/regression.rs", "time_core::regression::" + functionName) and
  call = computation(f, name).(TryExpr).getExpr() and
  callee(call) = "arithmetic" and
  arg(call, 2).(PathExpr).getPath().getQualifier().getText() = "ArithmeticOperation" and
  (
    if name = "accumulate" and multipleWrites(f)
    then got = "additional accumulator write"
    else got = ident(arg(call, 2)) + "(" + operand(arg(call, 0)) + "," + operand(arg(call, 1)) + ")"
  )
select "fit-" + name, call.getLocation().getFile().getRelativePath(),
  call.getLocation().getStartLine(), call.getLocation().getStartColumn(), wanted, got
