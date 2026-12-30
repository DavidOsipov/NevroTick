/**
 * @name Scoped reference influence paths
 * @description Explore modeled derived influence through two exact unsigned abs_diff calls.
 * @kind path-problem
 * @problem.severity recommendation
 * @id nevrotick/exploratory-reference-influence-paths
 */
import ReferencePrimitiveModel
import codeql.rust.dataflow.TaintTracking

module Config implements DataFlow::ConfigSig {
  predicate isSource(DataFlow::Node n) { referenceSource(n, _, "both") }
  predicate isSink(DataFlow::Node n) { referenceSink(n, "magnitude", _) }
  predicate isAdditionalFlowStep(DataFlow::Node before, DataFlow::Node after) {
    referencePrimitiveStep(before, after, "both")
  }
}
module Flow = TaintTracking::Global<Config>;
import Flow::PathGraph

from int index, Flow::PathNode source, Flow::PathNode sink
where referenceSource(source.getNode(), index, "both") and Flow::flowPath(source, sink)
select sink.getNode(), source, sink,
  "Reference parameter " + index.toString() +
    " may influence the magnitude through the scoped primitive model."
