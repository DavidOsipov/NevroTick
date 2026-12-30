/** Scoped primitive influence qualification: receiver. */
import ReferencePrimitiveModel
import codeql.rust.dataflow.TaintTracking
module Config implements DataFlow::ConfigSig {
  predicate isSource(DataFlow::Node n) { referenceSource(n, _, "receiver") }
  predicate isSink(DataFlow::Node n) { referenceSink(n, _, _) }
  predicate isAdditionalFlowStep(DataFlow::Node before, DataFlow::Node after) {
    referencePrimitiveStep(before, after, "receiver")
  }
}
module Flow = TaintTracking::Global<Config>;
from int index, string kind, int line, DataFlow::Node source, DataFlow::Node sink
where referenceSource(source, index, "receiver") and referenceSink(sink, kind, line) and
      Flow::flow(source, sink)
select index, kind, line
order by index, kind, line
