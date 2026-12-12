/** Require the checked numerator itself or a chain of immutable copies on the sole success exit. */

import Roles
import codeql.rust.dataflow.DataFlow

/** Local flow alone can include one branch of an expression that sometimes replaces the value. */
private string numerator(Function f, Expr e) {
  exists(Expr origin, DataFlow::ExprNode source, DataFlow::ExprNode destination |
    result = ["offset_numerator", "round_trip_numerator"] and
    origin = binding(f, result) and
    exists(checkedOperation(origin)) and
    origin = initializer+(e) and
    source.asExpr() = origin and
    destination.asExpr() = e and
    DataFlow::localFlow(source, destination)
  )
}

from Function f, StructExpr value, Expr e, string field, string got
where
  owner(f, "time-domain/src/exchange.rs", "time_domain::exchange::exchange_arithmetic") and
  field = ["offset", "round_trip"] and
  callee(f.getBody().getTailExpr()) = "Ok" and
  value = arg(f.getBody().getTailExpr(), 0) and
  e = value.getFieldExpr(field).getExpr().(StructExpr).getFieldExpr("numerator").getExpr() and
  (
    if exists(ReturnExpr r | r.getEnclosingCallable() = f and not callee(r.getExpr()) = "Err")
    then got = "additional return requires review"
    else
      if exists(numerator(f, e))
      then got = numerator(f, e)
      else got = "unverified numerator expression"
  )
select "return-" + field, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), field + "_numerator", got
