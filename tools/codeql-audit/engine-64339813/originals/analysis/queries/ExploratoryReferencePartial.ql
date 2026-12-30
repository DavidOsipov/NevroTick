/**
 * Bounded exploratory influence question, not a defect detector.
 * Trace the distinct row/anchor through exact reference encoding to the
 * magnitude passed to conversion; denominator is an independent constant control.
 */
import EngineModel
import codeql.rust.dataflow.DataFlow
import codeql.rust.dataflow.TaintTracking

predicate endpoint(Call c, int arg) {
  difference(c.getEnclosingCallable()) and
  engineBody(c.getStaticTarget(), "relative", "nevrotick_engine::relative::convert_seconds") and
  arg = [1, 2]
}

module Config implements DataFlow::ConfigSig {
  predicate isSource(DataFlow::Node n) {
    exists(Function f, int i | difference(f) and i = [0, 1] and n.asParameter() = f.getParam(i))
  }
  predicate isSink(DataFlow::Node n) {
    exists(Call c, int i | endpoint(c, i) and n.asExpr() = c.getPositionalArgument(i))
  }
}
module Flow = TaintTracking::Global<Config>;

int explorationLimit() { result = 5 }
module Explore = Flow::FlowExplorationFwd<explorationLimit/0>;
from Function f, int index, Explore::PartialPathNode source,
     Explore::PartialPathNode reached, int distance
where difference(f) and index = [0, 1] and
      source.getNode().asParameter() = f.getParam(index) and
      Explore::partialFlow(source, reached, distance)
select index, reached.getNode().toString(),
       reached.getNode().getLocation().getFile().getRelativePath(),
       reached.getNode().getLocation().getStartLine(), distance
order by index, distance
