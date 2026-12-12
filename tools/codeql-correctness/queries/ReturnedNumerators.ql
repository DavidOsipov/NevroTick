/**
 * Follow the two calculated numerators into the returned fields, including local aliases.
 * An unmodeled transformation yields a missing site and needs review.
 */

import Roles
import codeql.rust.dataflow.DataFlow

from
  Function f, StructExpr value, Expr e, string field, string got, DataFlow::ExprNode source,
  DataFlow::ExprNode destination
where
  owner(f, "time-domain/src/exchange.rs", "time_domain::exchange::exchange_arithmetic") and
  field = ["offset", "round_trip"] and
  got = ["offset_numerator", "round_trip_numerator"] and
  value = arg(f.getBody().getTailExpr(), 0) and
  e = value.getFieldExpr(field).getExpr().(StructExpr).getFieldExpr("numerator").getExpr() and
  source.asExpr() = binding(f, got) and
  destination.asExpr() = e and
  DataFlow::localFlow(source, destination)
select "return-" + field, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), field + "_numerator", got
