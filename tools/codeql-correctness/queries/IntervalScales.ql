// SPDX-License-Identifier: GPL-2.0-only
/** Keep the two local remainders attached to the proper exact numerator and seconds unit. */

import Roles

private string correction(MethodCallExpr next) {
  method(next) = "and_then" and
  exists(MethodCallExpr op |
    op = next.getPositionalArgument(0).(ClosureExpr).getClosureBody() and
    ident(op.getReceiver()) = "value" and
    result = method(op) + "(" + ident(op.getPositionalArgument(0)) + ")"
  )
}

private predicate corrected(Function f, Expr e, string role, string wanted, string got) {
  owner(f, "nevrotick-engine/src/measurement.rs",
    "nevrotick_engine::measurement::nominal_arithmetic") and
  (
    role = "phase" and
    wanted = "offset.numerator.checked_mul(NANOS_PER_SECOND).checked_sub(r1).checked_sub(r4)"
    or
    role = "round_trip" and
    wanted = "round_trip.numerator.checked_mul(NANOS_PER_SECOND).checked_add(r4).checked_sub(r1)"
  ) and
  exists(
    MethodCallExpr last, MethodCallExpr first, MethodCallExpr scale, MethodCallExpr numerator,
    MethodCallExpr source
  |
    last = checkedOperation(binding(f, role)) and
    e = last and
    first = last.getReceiver() and
    scale = first.getReceiver() and
    numerator = scale.getReceiver() and
    source = numerator.getReceiver() and
    ident(source.getReceiver()) = "arithmetic" and
    got =
      method(source) + "." + method(numerator) + "." + method(scale) + "(" +
        ident(scale.getPositionalArgument(0)) + ")." + correction(first) + "." + correction(last)
  )
}

private predicate seconds(Function f, Expr e, string role, string wanted, string got) {
  owner(f, "nevrotick-engine/src/quality.rs", "nevrotick_engine::quality::exact_intervals") and
  (
    exists(Const c |
      c.getLocation().getFile() = f.getLocation().getFile() and
      e = c.getBody() and
      role = c.getName().getText() and
      (
        role = "NANOS_PER_SECOND" and wanted = "1000000000"
        or
        role = "Q32_SECONDS_DENOMINATOR" and wanted = "4294967296"
        or
        role = "CORRECTED_SECONDS_DENOMINATOR" and wanted = "4294967296000000000"
      ) and
      got = e.(LiteralExpr).getTextValue().replaceAll("_", "")
    )
    or
    exists(StructExpr intervals, CallExpr conversion, string field, string value |
      intervals = arg(f.getBody().getTailExpr(), 0) and
      conversion = intervals.getFieldExpr(field).getExpr().(TryExpr).getExpr() and
      e = conversion and
      callee(conversion) = "interval_seconds" and
      role = "seconds-" + field and
      (
        field = "local" and
        wanted = "local/CORRECTED_SECONDS_DENOMINATOR" and
        value = ident(arg(e, 0))
        or
        field = "server" and wanted = "server/Q32_SECONDS_DENOMINATOR" and value = ident(arg(e, 0))
        or
        field = "round_trip" and
        wanted = "nominal_round_trip.numerator/CORRECTED_SECONDS_DENOMINATOR" and
        value = method(arg(e, 0).(MethodCallExpr).getReceiver()) + "." + method(arg(e, 0))
      ) and
      got = value + "/" + ident(arg(e, 1))
    )
  )
}

from Function f, Expr e, string role, string wanted, string got
where
  corrected(f, e, role, wanted, got)
  or
  seconds(f, e, role, wanted, got)
  or
  owner(f, "nevrotick-engine/src/relative.rs", "nevrotick_engine::relative::duration_nanoseconds") and
  exists(MethodCallExpr mapped, CallExpr conversion |
    mapped = f.getBody().getTailExpr() and
    method(mapped) = "map_err" and
    conversion = mapped.getReceiver() and
    e = arg(conversion, 0) and
    role = "duration" and
    wanted = "u64::try_from(duration.as_nanos)" and
    got =
      conversion.getFunction().(PathExpr).getPath().getQualifier().getText() + "::" +
        callee(conversion) + "(" + ident(e.(MethodCallExpr).getReceiver()) + "." + method(e) + ")"
  )
select "interval-" + role, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), wanted, got
