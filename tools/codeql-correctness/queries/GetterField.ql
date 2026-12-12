/**
 * A direct accessor returns a different field despite having a namesake on the same struct.
 * Require field resolution. An alias without a corresponding field is allowed.
 */

import Roles

from Function f, FieldExpr e, Struct s, string wanted, string got
where
  e.getLocation()
      .getFile()
      .getRelativePath()
      .matches(["crates/%/src/%.rs", "healthy/crates/%/src/%.rs", "faulty/crates/%/src/%.rs"]) and
  accessor(f, e, wanted, got) and
  wanted != got and
  e.getStructField() = s.getStructField(got) and
  exists(s.getStructField(wanted))
select "getter-field", e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
