/** Follow the nonconstant fit from its statistics to the two same-typed output slots. */

import Roles

/** Resolve the actual producer of each scalar, even through renamed immutable copies. */
private string statistic(Expr e) {
  exists(CallExpr producer |
    producer = initializer+(e).(TryExpr).getExpr() and
    (
      callee(producer) = "response_mean" and result = "mean_y"
      or
      callee(producer) = "response_covariance" and result = "covariance"
    )
  )
}

private predicate constructor(Expr e, string typeName) {
  callee(e) = "new" and
  e.(CallExpr).getFunction().(PathExpr).getPath().getQualifier().getText() = typeName
}

/** A coefficient deliberately shadows the raw scalar. Inspect both sides of that conversion. */
private string coefficient(Function f, Expr e) {
  exists(CallExpr checked, string role |
    checked = initializer+(e).(TryExpr).getExpr() and
    constructor(checked, "Coefficient") and
    role = ["phase", "rate"] and
    binding(f, role) = initializer+(arg(checked, 0)) and
    arg(checked, 1).(PathExpr).getPath().getQualifier().getText() = "ArithmeticOperation" and
    result = role + ":" + ident(arg(checked, 1))
  )
}

from Function f, Expr e, string rule, string wanted, string got
where
  (
    owner(f, "time-core/src/regression.rs", "time_core::regression::fit") and
    e = f.getBody().getTailExpr() and
    callee(e) = "line_from_response" and
    rule = "fit-arguments" and
    wanted = "mean_y,covariance" and
    got = statistic(arg(e, 2)) + "," + statistic(arg(e, 3))
    or
    owner(f, "time-core/src/regression.rs", "time_core::regression::line_from_response") and
    exists(CallExpr line, int slot |
      callee(f.getBody().getTailExpr()) = "Ok" and
      line = arg(f.getBody().getTailExpr(), 0) and
      constructor(line, "FixtureLine") and
      (
        slot = 1 and rule = "fit-output-phase" and wanted = "phase:Subtract"
        or
        slot = 2 and rule = "fit-output-rate" and wanted = "rate:Divide"
      ) and
      e = arg(line, slot) and
      (
        if exists(ReturnExpr r | r.getEnclosingCallable() = f and not callee(r.getExpr()) = "Err")
        then got = "additional return requires review"
        else
          if exists(coefficient(f, e))
          then got = coefficient(f, e)
          else got = "unverified coefficient"
      )
    )
  )
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
