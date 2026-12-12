/** Phase uses Q33, signed round trip uses Q32. Check the scale consumed at rounding. */

import Roles

from Function f, CallExpr e, string name, string wanted
where
  (
    name = "round_offset" and wanted = "Phase"
    or
    name = "round_round_trip" and wanted = "RoundTrip"
  ) and
  owner(f, "time-domain/src/rounding.rs", "time_domain::rounding::" + name) and
  e.getEnclosingCallable() = f and
  callee(e) = "round" and
  arg(e, 1).(PathExpr).getPath().getQualifier().getText() = "Scale"
select "scale-" + name, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, ident(arg(e, 1))
