/** A zero-width QPC bracket is allowed. FILETIME uses high bits followed by low bits. */

import Roles

private predicate coordinate(Function f, Expr e, string rule, string wanted, string got) {
  owner(f, "windows-platform-native/src/clock_coordinates.rs",
    "windows_platform_native::clock_coordinates::read_coordinates") and
  e.getEnclosingCallable() = f and
  e = any(IfExpr branch).getCondition() and
  exists(BinaryExpr comparison, string observed |
    comparison = e and
    rule = "qpc-order" and
    wanted = "qpc_after<qpc_before" and
    observed =
      ident(comparison.getLhs()) + comparison.getOperatorName() + ident(comparison.getRhs()) and
    if observed = "qpc_before>qpc_after" then got = wanted else got = observed
  )
  or
  wanted = ["qpc_before", "qpc_after"] and
  owner(f, "windows-platform-native/src/clock_coordinates.rs",
    "<windows_platform_native::clock_coordinates::ClockCoordinates>::" + wanted) and
  rule = "native-" + wanted and
  accessor(f, e, wanted, got)
}

private predicate filetime(Function f, Expr e, string rule, string wanted, string got) {
  owner(f, "windows-platform-native/src/windows_clock.rs",
    "<windows_platform_native::windows_clock::SystemClockCalls as windows_platform_native::clock_coordinates::ClockCalls>::filetime") and
  exists(BinaryExpr joined |
    joined = f.getBody().getTailExpr() and
    (
      exists(BinaryExpr shift |
        shift = initializer(joined.getLhs()) and
        e = shift and
        rule = "filetime-high" and
        wanted = "high<<u32::BITS" and
        got =
          member(arg(shift.getLhs(), 0)) + shift.getOperatorName() +
            shift.getRhs().(PathExpr).getPath().getQualifier().getText() + "::" +
            ident(shift.getRhs())
      )
      or
      rule = "filetime-low" and
      wanted = "|low" and
      e = joined.getRhs() and
      got = joined.getOperatorName() + member(arg(e, 0))
    )
  )
}

from Function f, Expr e, string rule, string wanted, string got
where coordinate(f, e, rule, wanted, got) or filetime(f, e, rule, wanted, got)
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
