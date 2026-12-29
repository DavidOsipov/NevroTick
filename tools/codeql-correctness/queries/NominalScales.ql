// SPDX-License-Identifier: GPL-2.0-only
/** Check both exact nanosecond scales and the separate divisors consumed in seconds. */

import Roles

/** Keep full decimal precision. The seconds divisors exceed the range of a QL int. */
private string literal(Expr e) { result = e.(LiteralExpr).getTextValue().replaceAll("_", "") }

private predicate scale(string kind, string role, string bits, string divisor) {
  kind = "NominalPhaseNs" and role = "phase" and bits = "33" and divisor = "8589934592000000000"
  or
  kind = "NominalRoundTripNs" and
  role = "round-trip" and
  bits = "32" and
  divisor = "4294967296000000000"
}

from Function f, Expr e, string rule, string wanted, string got
where
  exists(string kind, string role, string bits, string divisor, string name |
    scale(kind, role, bits, divisor) and
    owner(f, "nevrotick-engine/src/measurement.rs",
      "<nevrotick_engine::measurement::" + kind + ">::" + name) and
    rule = "nominal-" + role + "-" + name and
    e = f.getBody().getTailExpr() and
    (
      name = "denominator" and
      wanted = "1u64<<" + bits and
      exists(BinaryExpr shift |
        shift = e and
        got = literal(shift.getLhs()) + shift.getOperatorName() + literal(shift.getRhs())
      )
      or
      name = "seconds" and
      wanted = "nominal_seconds(self.numerator," + divisor + ")" and
      exists(FieldExpr numerator |
        numerator = arg(e, 0) and
        got =
          callee(e) + "(" + ident(numerator.getContainer()) + "." + member(numerator) + "," +
            literal(arg(e, 1)) + ")"
      )
    )
  )
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
