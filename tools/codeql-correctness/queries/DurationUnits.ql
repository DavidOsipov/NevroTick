// SPDX-License-Identifier: GPL-2.0-only
/**
 * Find duration counts reused with a different unit and no intervening scaling.
 * The source projection omits std, so API spellings are syntactic. Renamed
 * imports can escape this check and a local Duration can share these names.
 */

import rust

private predicate durationUnit(string u) { u = ["secs", "millis", "micros", "nanos"] }

private predicate durationType(Path p) {
  p.getText() = "Duration" and
  (
    not p.hasQualifier()
    or
    p.getQualifier().getText() = "time" and
    p.getQualifier().getQualifier().getText() = ["std", "core"] and
    not p.getQualifier().getQualifier().hasQualifier()
  )
}

/** Follow only operations which preserve the unit, even if they lose precision. */
private Expr unscaledInput(Expr value) {
  result = value.(ParenExpr).getExpr()
  or
  result = value.(CastExpr).getExpr()
  or
  exists(CallExpr conversion, Path p |
    conversion = value.(TryExpr).getExpr() and
    p = conversion.getFunction().(PathExpr).getPath() and
    p.getText() = "try_from" and
    p.getQualifier().getText() = "u64" and
    not p.getQualifier().hasQualifier() and
    result = conversion.getSyntacticPositionalArgument(0)
  )
  or
  exists(Variable v |
    v = value.(VariableReadAccess).getVariable() and
    v.isImmutable() and
    result = v.getLetStmt().getInitializer()
  )
}

/** A direct conversion or an immutable copy retains the original count's unit. */
private string countUnit(Expr value) {
  exists(MethodCallExpr getter |
    durationUnit(result) and
    getter = unscaledInput*(value) and
    getter.getIdentifier().getText() = "as_" + result and
    getter.getArgList().getNumberOfArgs() = 0
  )
}

/** Arithmetic and comparisons require the two counts to have the same scale. */
private predicate pair(Expr e, Expr lhs, Expr rhs) {
  exists(BinaryExpr op |
    e = op and
    op.getOperatorName() = ["+", "-", "==", "!=", "<", "<=", ">", ">="] and
    lhs = op.getLhs() and
    rhs = op.getRhs()
  )
  or
  exists(MethodCallExpr call |
    e = call and
    call.getIdentifier().getText() =
      ["min", "max", "abs_diff", "checked_add", "checked_sub", "saturating_add", "saturating_sub"] and
    call.getArgList().getNumberOfArgs() = 1 and
    lhs = call.getReceiver() and
    rhs = call.getPositionalArgument(0)
  )
}

from Expr e, string rule, string expected, string actual
where
  (
    e.getLocation().getFile().getRelativePath().matches("crates/%/src/%.rs") or
    e.getLocation().getFile().getRelativePath() = "units.rs"
  ) and
  durationUnit(expected) and
  expected != actual and
  (
    rule = "duration-unit" and
    exists(CallExpr call, Path constructor |
      e = call and
      constructor = call.getFunction().(PathExpr).getPath() and
      durationType(constructor.getQualifier()) and
      constructor.getText() = "from_" + expected and
      call.getArgList().getNumberOfArgs() = 1 and
      actual = countUnit(call.getSyntacticPositionalArgument(0))
    )
    or
    rule = "duration-arithmetic" and
    exists(Expr lhs, Expr rhs |
      pair(e, lhs, rhs) and expected = countUnit(lhs) and actual = countUnit(rhs)
    )
  )
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), expected, actual
