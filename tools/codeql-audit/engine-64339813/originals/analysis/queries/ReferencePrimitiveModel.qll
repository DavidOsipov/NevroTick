/**
 * Session-scoped taint summary for the two selected unsigned abs_diff calls.
 * Justified by selected Rust core/src/num/uint_macros.rs:3193.
 * This models derived influence only. It grants no arithmetic/branch/identity proof.
 */
import EngineModel
import codeql.rust.dataflow.DataFlow

predicate referenceSource(DataFlow::Node n, int index, string variant) {
  variant = ["both", "receiver", "argument", "wrong_target", "broken_source"] and
  exists(Function f |
    difference(f) and index = [0, 1] and n.asParameter() = f.getParam(index) and
    (variant != "broken_source" or index = 0)
  )
}

predicate selectedPrimitive(MethodCall c) {
  difference(c.getEnclosingCallable()) and
  c.getLocation().getStartLine() = [522, 524] and
  c.getStaticTarget().getCanonicalPath() = "<core::u128>::abs_diff" and
  c.getNumberOfPositionalArguments() = 1
}

predicate referenceSink(DataFlow::Node n, string kind, int line) {
  exists(MethodCall c |
    selectedPrimitive(c) and n.asExpr() = c and kind = "call_result" and
    line = c.getLocation().getStartLine()
  )
  or
  exists(Call c, int argument |
    difference(c.getEnclosingCallable()) and
    engineBody(c.getStaticTarget(), "relative", "nevrotick_engine::relative::convert_seconds") and
    n.asExpr() = c.getPositionalArgument(argument) and
    (argument = 1 and kind = "magnitude" or argument = 2 and kind = "denominator") and
    line = c.getLocation().getStartLine()
  )
}

predicate referencePrimitiveStep(DataFlow::Node before, DataFlow::Node after, string variant) {
  variant = ["both", "receiver", "argument", "wrong_target", "broken_source"] and
  exists(MethodCall c |
    difference(c.getEnclosingCallable()) and c.getLocation().getStartLine() = [522, 524] and
    c.getNumberOfPositionalArguments() = 1 and
    (
      variant = "wrong_target" and c.getStaticTarget().getCanonicalPath() = "<core::i128>::abs_diff"
      or
      variant != "wrong_target" and selectedPrimitive(c)
    ) and
    after.asExpr() = c and
    (
      variant = ["both", "receiver", "wrong_target", "broken_source"] and
      before.asExpr() = c.getReceiver()
      or
      variant = ["both", "argument", "wrong_target", "broken_source"] and
      before.asExpr() = c.getPositionalArgument(0)
    )
  )
}
