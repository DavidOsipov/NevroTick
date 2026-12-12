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

from CallExpr e, Path constructor, MethodCallExpr getter, string expected, string actual
where
  (
    e.getLocation().getFile().getRelativePath().matches("crates/%/src/%.rs") or
    e.getLocation().getFile().getRelativePath() = "units.rs"
  ) and
  durationUnit(expected) and
  durationUnit(actual) and
  expected != actual and
  constructor = e.getFunction().(PathExpr).getPath() and
  durationType(constructor.getQualifier()) and
  constructor.getText() = "from_" + expected and
  e.getArgList().getNumberOfArgs() = 1 and
  getter = unscaledInput*(e.getSyntacticPositionalArgument(0)) and
  getter.getIdentifier().getText() = "as_" + actual and
  getter.getArgList().getNumberOfArgs() = 0
select "duration-unit", e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), expected, actual
