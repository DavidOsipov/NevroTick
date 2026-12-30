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

from Function f, int sourceIndex, Call c, int argumentIndex, DataFlow::Node source, DataFlow::Node dest
where
  difference(f) and sourceIndex = [0, 1] and
  source.asParameter() = f.getParam(sourceIndex) and
  endpoint(c, argumentIndex) and dest.asExpr() = c.getPositionalArgument(argumentIndex) and
  Flow::flow(source, dest)
select sourceIndex, argumentIndex, c.getLocation().getStartLine()
order by sourceIndex, argumentIndex
