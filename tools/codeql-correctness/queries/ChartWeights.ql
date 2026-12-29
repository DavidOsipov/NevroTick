// SPDX-License-Identifier: GPL-2.0-only
/** Check inverse distance for phase and inverse variance for rate through both chart means. */

import Roles

private predicate sums(Function f, string name) {
  name = ["with_values", "finish"] and
  owner(f, "time-core/src/combination/chart/reduction.rs",
    "<time_core::combination::chart::reduction::ChartSums>::" + name)
}

/** Arithmetic methods in this reduction use a checked result with an error conversion. */
private MethodCallExpr operation(Expr e) {
  exists(MethodCallExpr mapped |
    mapped = e.(TryExpr).getExpr() and
    method(mapped) = "map_err" and
    result = mapped.getReceiver() and
    result.getArgList().getNumberOfArgs() = 2
  )
}

private string exactValue(CallExpr call) {
  callee(call) = "exact" and
  (
    result = arg(call, 0).(FloatLiteralExpr).getTextValue()
    or
    exists(FieldExpr field |
      field = arg(call, 0) and
      result = ident(field.getContainer()) + "." + member(field)
    )
  )
}

/** Resolve the original measured quantities, exact operands and earlier checked weights. */
private string term(Function f, Expr e) {
  e.getEnclosingCallable() = f and
  (
    result = exactValue(initializer*(e).(TryExpr).getExpr())
    or
    ident(e.(FieldExpr).getContainer()) = "self" and result = "self." + member(e)
    or
    result = ["phase", "rate", "variance", "phase_weight", "rate_weight"] and
    binding(f, result) = initializer+(e)
  )
}

private string binary(Function f, MethodCallExpr op) {
  result =
    term(f, op.getReceiver()) + "." + method(op) + "(" + term(f, op.getPositionalArgument(0)) + ")"
}

private predicate weights(Function f, Expr e, string role, string wanted, string got) {
  sums(f, "with_values") and
  (
    role = "phase_weight" and wanted = "1.0.divide_positive(values.distance)"
    or
    role = "variance" and wanted = "values.rate_sd.multiply(values.rate_sd)"
    or
    role = "rate_weight" and wanted = "1.0.divide_positive(variance)"
  ) and
  e = operation(binding(f, role)) and
  got = binary(f, e)
}

/** Start with each returned sum. A weighted value must use the matching observation and weight. */
private predicate accumulated(Function f, Expr e, string role, string wanted, string got) {
  sums(f, "with_values") and
  exists(StructExpr output, string field, MethodCallExpr add |
    callee(f.getBody().getTailExpr()) = "Ok" and
    output = arg(f.getBody().getTailExpr(), 0) and
    add = operation(initializer+(output.getFieldExpr(field).getExpr())) and
    e = add and
    role = field + "_sum" and
    (
      (
        field = "phase_weight" and wanted = "self.phase_weight.add(phase_weight)"
        or
        field = "rate_weight" and wanted = "self.rate_weight.add(rate_weight)"
      ) and
      got = binary(f, add)
      or
      (
        field = "phase" and wanted = "self.phase.add(phase_weight.multiply(phase))"
        or
        field = "rate" and wanted = "self.rate.add(rate_weight.multiply(rate))"
      ) and
      exists(MethodCallExpr product |
        product = operation(initializer+(add.getPositionalArgument(0))) and
        got = term(f, add.getReceiver()) + "." + method(add) + "(" + binary(f, product) + ")"
      )
    )
  )
}

/** Bind each mean to the error returned in its own physical units. */
private predicate mean(Function f, Expr e, string role, string wanted, string got) {
  sums(f, "finish") and
  exists(StructExpr output, string field, MethodCallExpr read |
    (
      field = "phase" and wanted = "self.phase.divide_positive(self.phase_weight)"
      or
      field = "rate" and wanted = "self.rate.divide_positive(self.rate_weight)"
    ) and
    role = field + "_mean" and
    callee(f.getBody().getTailExpr()) = "Ok" and
    output = arg(f.getBody().getTailExpr(), 0) and
    read = output.getFieldExpr(field + "_error").getExpr() and
    method(read) = "error" and
    e = operation(initializer+(read.getReceiver())) and
    got = binary(f, e)
  )
}

from Function f, Expr e, string role, string wanted, string got
where
  weights(f, e, role, wanted, got)
  or
  accumulated(f, e, role, wanted, got)
  or
  mean(f, e, role, wanted, got)
select "chart-" + role, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
