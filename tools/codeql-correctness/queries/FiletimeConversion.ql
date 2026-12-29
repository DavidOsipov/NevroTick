// SPDX-License-Identifier: GPL-2.0-only
/** Check how Engine splits a FILETIME magnitude and places it on either side of 1970. */

import Roles

/** The epoch distance is in 100 ns ticks. Compare decimal digits without narrowing. */
private predicate tickConstant(Function f, Expr e, string rule, string wanted, string got) {
  exists(Const c |
    c.getLocation().getFile() = f.getLocation().getFile() and
    (
      c.getName().getText() = "UNIX_EPOCH_FILETIME" and
      rule = "filetime-epoch" and
      wanted = "116444736000000000"
      or
      c.getName().getText() = "FILETIME_TICKS_PER_SECOND" and
      rule = "filetime-frequency" and
      wanted = "10000000"
    ) and
    e = c.getBody() and
    got = e.(LiteralExpr).getTextValue().replaceAll("_", "")
  )
}

/** Follow immutable reads of the original ticks and the designated elapsed duration. */
private predicate rawTicks(Function f, Expr use) {
  exists(Variable v |
    v = initializer*(use).(VariableReadAccess).getVariable() and
    v.isImmutable() and
    v.getParameter() = f.getParam(0)
  )
}

private predicate durationPart(Function f, Expr e, string rule, string wanted, string got) {
  exists(CallExpr offset, BinaryExpr part |
    offset = binding(f, "offset") and
    offset.getFunction().(PathExpr).getPath().getQualifier().getText() = "Duration" and
    callee(offset) = "new" and
    (
      part = arg(offset, 0) and
      rule = "filetime-seconds" and
      wanted = "elapsed/FILETIME_TICKS_PER_SECOND"
      or
      exists(MethodCallExpr conversion, BinaryExpr scale |
        binding(f, "subsecond") = initializer+(arg(offset, 1)) and
        conversion = binding(f, "subsecond").(TryExpr).getExpr() and
        method(conversion) = "ok" and
        callee(conversion.getReceiver()) = "try_from" and
        scale = arg(conversion.getReceiver(), 0) and
        (
          part = scale.getLhs().(ParenExpr).getExpr() and
          rule = "filetime-remainder" and
          wanted = "elapsed%FILETIME_TICKS_PER_SECOND"
          or
          part = scale and rule = "filetime-nanoseconds" and wanted = "remainder*100"
        )
      )
    ) and
    e = part and
    (
      rule = "filetime-nanoseconds" and
      got = "remainder" + part.getOperatorName() + part.getRhs().(LiteralExpr).getTextValue()
      or
      rule != "filetime-nanoseconds" and
      binding(f, "elapsed") = initializer+(part.getLhs()) and
      got = "elapsed" + part.getOperatorName() + ident(part.getRhs())
    )
  )
}

/** Equality belongs to the nonnegative branch. Both arms use the same computed offset. */
private predicate direction(Function f, Expr e, string rule, string wanted, string got) {
  exists(IfExpr branch |
    branch = f.getBody().getTailExpr() and
    (
      exists(BinaryExpr test |
        test = branch.getCondition() and
        e = test and
        rawTicks(f, test.getLhs()) and
        rule = "filetime-direction" and
        wanted = "filetime<UNIX_EPOCH_FILETIME" and
        got = "filetime" + test.getOperatorName() + ident(test.getRhs())
      )
      or
      exists(MethodCallExpr op |
        (
          op = branch.getThen().getTailExpr() and
          rule = "filetime-before" and
          wanted = "UNIX_EPOCH.checked_sub(offset)"
          or
          op = branch.getElse().(BlockExpr).getTailExpr() and
          rule = "filetime-at-or-after" and
          wanted = "UNIX_EPOCH.checked_add(offset)"
        ) and
        e = op and
        binding(f, "offset") = initializer+(op.getPositionalArgument(0)) and
        got = ident(op.getReceiver()) + "." + method(op) + "(offset)"
      )
    )
  )
}

from Function f, Expr e, string rule, string wanted, string got
where
  owner(f, "nevrotick-engine/src/clock_capture.rs",
    "nevrotick_engine::clock_capture::wall_from_filetime") and
  (
    tickConstant(f, e, rule, wanted, got)
    or
    exists(MethodCallExpr magnitude |
      magnitude = binding(f, "elapsed") and
      e = magnitude and
      rawTicks(f, magnitude.getReceiver()) and
      rule = "filetime-magnitude" and
      wanted = "filetime.abs_diff(UNIX_EPOCH_FILETIME)" and
      got = "filetime." + method(magnitude) + "(" + ident(magnitude.getPositionalArgument(0)) + ")"
    )
    or
    durationPart(f, e, rule, wanted, got)
    or
    direction(f, e, rule, wanted, got)
  )
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
