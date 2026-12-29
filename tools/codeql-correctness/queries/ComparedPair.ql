// SPDX-License-Identifier: GPL-2.0-only
/** Flag duplicate comparisons and incompatible requirements on one pair of immutable values. */

import rust

/** Translate a comparison to the order of the first pair, without evaluating either operand. */
private string reversed(string op) {
  op = "<" and result = ">"
  or
  op = ">" and result = "<"
  or
  op = "<=" and result = ">="
  or
  op = ">=" and result = "<="
  or
  op = ["==", "!="] and result = op
}

private predicate comparison(Expr e, Variable a, Variable b, string op) {
  exists(BinaryExpr cmp |
    (cmp = e or cmp = e.(ParenExpr).getExpr()) and
    op = cmp.getOperatorName() and
    op = ["<", "<=", ">", ">=", "==", "!="] and
    a = cmp.getLhs().(VariableReadAccess).getVariable() and
    b = cmp.getRhs().(VariableReadAccess).getVariable() and
    a != b and
    a.isImmutable() and
    b.isImmutable()
  )
}

private predicate disjoint(string first, string second) {
  first = "<" and second = [">", ">=", "=="]
  or
  first = ">" and second = ["<", "<=", "=="]
  or
  first = "==" and second = "!="
}

from
  BinaryExpr test, Variable a, Variable b, string first, string second, string op, string path,
  string problem
where
  path = test.getLocation().getFile().getRelativePath() and
  (path.matches("crates/%/src/%.rs") or path = "units.rs") and
  op = test.getOperatorName() and
  op = ["&&", "||"] and
  comparison(test.getLhs(), a, b, first) and
  (
    comparison(test.getRhs(), a, b, second)
    or
    exists(string swapped | comparison(test.getRhs(), b, a, swapped) and second = reversed(swapped))
  ) and
  (
    first = second and problem = "duplicate"
    or
    op = "&&" and
    (disjoint(first, second) or disjoint(second, first)) and
    problem = "incompatible"
  )
select "compared-pair", path, test.getLocation().getStartLine(),
  test.getLocation().getStartColumn(), "distinct compatible comparisons",
  problem + " (a " + first + " b " + op + " a " + second + " b)"
