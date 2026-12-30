/** Scoped primitive influence qualification: broken_source. */
import ReferencePrimitiveModel
import codeql.rust.dataflow.TaintTracking
module Config implements DataFlow::ConfigSig {
  predicate isSource(DataFlow::Node n) { referenceSource(n, _, "broken_source") }
  predicate isSink(DataFlow::Node n) { referenceSink(n, _, _) }
  predicate isAdditionalFlowStep(DataFlow::Node before, DataFlow::Node after) {
    referencePrimitiveStep(before, after, "broken_source")
  }
}
module Flow = TaintTracking::Global<Config>;
from int index, string kind, int line, DataFlow::Node source, DataFlow::Node sink
where referenceSource(source, index, "broken_source") and referenceSink(sink, kind, line) and
      Flow::flow(source, sink)
select index, kind, line
order by index, kind, line
