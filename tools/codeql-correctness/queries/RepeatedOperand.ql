// SPDX-License-Identifier: GPL-2.0-only
/**
 * Flag the same immutable local on both sides of a difference or bound.
 * Only direct reads count. Neither repeated calls nor equal spellings in
 * different scopes establish operand identity.
 */

import rust

private predicate pair(Expr site, Expr lhs, Expr rhs, string op) {
  exists(BinaryExpr b |
    site = b and
    op = b.getOperatorName() and
    op = "-" and
    lhs = b.getLhs() and
    rhs = b.getRhs()
  )
  or
  exists(MethodCallExpr m |
    site = m and
    op = m.getIdentifier().getText() and
    op =
      [
        "checked_sub", "saturating_sub", "abs_diff", "max", "min", "duration_since",
        "checked_duration_since", "saturating_duration_since"
      ] and
    m.getArgList().getNumberOfArgs() = 1 and
    lhs = m.getReceiver() and
    rhs = m.getPositionalArgument(0)
  )
}

from Expr site, VariableReadAccess lhs, VariableReadAccess rhs, Variable v, string op, string path
where
  path = site.getLocation().getFile().getRelativePath() and
  (path.matches("crates/%/src/%.rs") or path = "units.rs") and
  pair(site, lhs, rhs, op) and
  v = lhs.getVariable() and
  v.isImmutable() and
  rhs.getVariable() = v
select "repeated-operand", path, site.getLocation().getStartLine(),
  site.getLocation().getStartColumn(), "different operands", op
