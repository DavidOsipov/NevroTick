// SPDX-License-Identifier: GPL-2.0-only
/** Check outward Q33 subtraction at the returned endpoints of the conditioned forecast. */

import Roles

private predicate difference(Function f) {
  owner(f, "time-core/src/combination/conditioned.rs",
    "time_core::combination::conditioned::support_difference")
}

/** Both the phase and growth enclosures must use this forecast's prediction. */
private string prediction(Function f, Expr e) {
  e.getEnclosingCallable() = f and result = e.(FloatLiteralExpr).getTextValue()
  or
  exists(MethodCallExpr getter, FieldExpr field |
    getter = e and
    field = getter.getReceiver() and
    inputAt(f, field.getContainer(), 1) and
    getter.getArgList().getNumberOfArgs() = 0 and
    result = member(field) + "." + method(getter) + "()"
  )
}

private predicate enclosure(Function f, Expr e, string role, string wanted, string got) {
  (
    role = "phase" and
    wanted = "enclose_labeled_scalars(label,prediction.phase(),prediction.phase_error())"
    or
    role = "growth" and wanted = "enclose_labeled_scalars(label,0.0,prediction.growth_upper())"
  ) and
  exists(CallExpr call |
    e = binding(f, role) and
    member(e) = "0" and
    call = e.(FieldExpr).getContainer().(TryExpr).getExpr() and
    inputAt(f, arg(call, 0), 0) and
    got =
      callee(call) + "(label," + prediction(f, arg(call, 1)) + "," + prediction(f, arg(call, 2)) +
        ")"
  )
}

/** Identify the support by tuple position, even when the endpoints are renamed. */
private string value(Function f, Expr e) {
  inputAt(f, e, 2) and result = "displacement"
  or
  exists(int i |
    immutableVariable(e).getPat() = f.getParam(3).getPat().(TuplePat).getField(i) and
    (
      i = 0 and result = "low"
      or
      i = 1 and result = "high"
    )
  )
  or
  exists(MethodCallExpr endpoint, string name |
    name = ["phase", "growth"] and
    endpoint = e and
    binding(f, name) = initializer+(endpoint.getReceiver()) and
    endpoint.getArgList().getNumberOfArgs() = 0 and
    result = name + "." + method(endpoint) + "()"
  )
}

private string wide(Function f, CallExpr convert) {
  result =
    convert.getFunction().(PathExpr).getPath().getQualifier().getText() + "::" + callee(convert) +
      "(" + value(f, arg(convert, 0)) + ")"
}

private string pair(Function f, BinaryExpr op) {
  result = wide(f, op.getLhs()) + op.getOperatorName() + wide(f, op.getRhs())
}

/** Require the same radius at both returned bounds and opposite phase endpoints. */
private predicate bound(Function f, Expr e, string role, string wanted, string got) {
  exists(int i, TupleExpr output, BinaryExpr outer |
    (
      i = 0 and role = "lower" and wanted = "i128::from(low)-i128::from(phase.upper())-radius"
      or
      i = 1 and role = "upper" and wanted = "i128::from(high)-i128::from(phase.lower())+radius"
    ) and
    callee(f.getBody().getTailExpr()) = "Ok" and
    output = arg(f.getBody().getTailExpr(), 0) and
    outer = initializer+(output.getField(i)) and
    e = outer and
    binding(f, "radius") = initializer+(outer.getRhs()) and
    got = pair(f, outer.getLhs()) + outer.getOperatorName() + "radius"
  )
}

from Function f, Expr e, string role, string wanted, string got
where
  difference(f) and
  (
    enclosure(f, e, role, wanted, got)
    or
    role = "radius" and
    e = binding(f, role) and
    wanted = "i128::from(displacement)+i128::from(growth.upper())" and
    got = pair(f, e)
    or
    bound(f, e, role, wanted, got)
  )
select "forecast-" + role, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), wanted, got
