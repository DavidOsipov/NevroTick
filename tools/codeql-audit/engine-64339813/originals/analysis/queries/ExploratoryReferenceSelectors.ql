/** Independently inventory source, sink, and exact unresolved primitive identities. */
import EngineModel
import codeql.rust.dataflow.DataFlow

from string role, int index, string identity, int line
where
  exists(Function f, DataFlow::Node n |
    difference(f) and index = [0, 1] and n.asParameter() = f.getParam(index) and
    role = "source" and identity = f.getCanonicalPath() and line = n.getLocation().getStartLine()
  )
  or
  exists(Call c, DataFlow::Node n |
    difference(c.getEnclosingCallable()) and
    engineBody(c.getStaticTarget(), "relative", "nevrotick_engine::relative::convert_seconds") and
    index = [1, 2] and n.asExpr() = c.getPositionalArgument(index) and
    role = "sink" and identity = c.getStaticTarget().getCanonicalPath() and
    line = n.getLocation().getStartLine()
  )
  or
  exists(Call c |
    difference(c.getEnclosingCallable()) and c.getTargetName() = "abs_diff" and
    role = "abs_diff_target" and index = -1 and
    identity = c.getStaticTarget().getCanonicalPath() and line = c.getLocation().getStartLine()
  )
select role, index, identity, line
order by role, index, line
