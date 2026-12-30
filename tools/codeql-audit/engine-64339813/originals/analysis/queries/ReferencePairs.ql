/** Check value-preserving input to argument pairs. Do not infer sign or rounding from flow. */
import EngineModel
import codeql.rust.dataflow.DataFlow

from Function f, int i, Call c, string binding, DataFlow::Node source, DataFlow::Node dest
where
  ticks(f, c, binding) and i = [0, 1] and
  source.asParameter() = f.getParam(i) and
  dest.asExpr() = c.getPositionalArgument(0) and
  DataFlow::localFlow(source, dest)
select i, binding, c.getLocation().getStartLine()
order by i
