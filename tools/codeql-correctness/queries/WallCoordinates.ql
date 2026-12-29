// SPDX-License-Identifier: GPL-2.0-only
/** One epoch shift precedes the split into Q32 ticks and the exact fractional remainder. */

import Roles

private predicate stage(string name, string wanted) {
  name = "offset" and wanted = "NTP_UNIX_OFFSET_SECONDS.checked_mul(NANOS_PER_SECOND)"
  or
  name = "nanoseconds" and wanted = "unix_nanoseconds.checked_add(offset)"
  or
  name = "scaled" and wanted = "nanoseconds.checked_mul(Q32_SCALE)"
}

private predicate split(Function f, string name, MethodCallExpr op, string wanted) {
  exists(MethodCallExpr mapped, CallExpr conversion, StructExpr value |
    value = arg(f.getBody().getTailExpr(), 0) and
    mapped = initializer(value.getFieldExpr(name).getExpr()).(TryExpr).getExpr() and
    method(mapped) = "map_err" and
    conversion = mapped.getReceiver() and
    (
      name = "coordinate" and
      callee(conversion) = "new" and
      wanted = "scaled.div_euclid(NANOS_PER_SECOND)"
      or
      name = "remainder" and
      callee(conversion) = "try_from" and
      wanted = "scaled.rem_euclid(NANOS_PER_SECOND)"
    ) and
    op = arg(conversion, 0) and
    checkedBindingUse(f, op.getReceiver(), "scaled")
  )
}

from Function f, MethodCallExpr op, string name, string wanted, string got
where
  owner(f, "nevrotick-engine/src/measurement.rs", "nevrotick_engine::measurement::convert_wall") and
  (
    stage(name, wanted) and op = checkedOperation(binding(f, name))
    or
    split(f, name, op, wanted)
  ) and
  got = ident(op.getReceiver()) + "." + method(op) + "(" + ident(op.getPositionalArgument(0)) + ")"
select "wall-" + name, op.getLocation().getFile().getRelativePath(),
  op.getLocation().getStartLine(), op.getLocation().getStartColumn(), wanted, got
