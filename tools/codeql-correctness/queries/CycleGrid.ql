// SPDX-License-Identifier: GPL-2.0-only
/** Check the 100 ns capture grid and the direction of the synthetic wall displacement. */

import Roles

private predicate capture(Function f) {
  f.getName().getText() = "capture" and
  f.getLocation().getFile().getRelativePath() =
    ["", "healthy/", "faulty/"] +
      "crates/nevrotick-engine/src/nts_ke_experiment/recovery/history_worker/phase/cycle.rs"
}

private string digits(Expr e) { result = e.(LiteralExpr).getTextValue().replaceAll("_", "") }

/** There are 10^9 / 100 ticks per second. Round once before taking the magnitude. */
private predicate conversion(Function f, Expr e, string name, string wanted, string got) {
  exists(MethodCallExpr rounding, BinaryExpr scale, MethodCallExpr reading, FieldExpr source |
    rounding = binding(f, "ticks") and
    e = rounding and
    scale = rounding.getReceiver().(ParenExpr).getExpr() and
    reading = scale.getLhs() and
    source = reading.getReceiver() and
    name = "ticks" and
    wanted = "self.delivered_seconds.get*10000000.0:round_ties_even" and
    got =
      ident(source.getContainer()) + "." + member(source) + "." + method(reading) +
        scale.getOperatorName() + digits(scale.getRhs()) + ":" + method(rounding)
  )
  or
  exists(CallExpr convert, BinaryExpr scale, MethodCallExpr magnitude |
    convert = binding(f, "offset").(TryExpr).getExpr().(MethodCallExpr).getReceiver() and
    e = convert and
    scale = arg(convert, 0) and
    magnitude = scale.getLhs() and
    binding(f, "ticks") = initializer+(magnitude.getReceiver()) and
    name = "offset" and
    wanted = "Duration::try_from_secs_f64(ticks.abs/10000000.0)" and
    got =
      convert.getFunction().(PathExpr).getPath().getQualifier().getText() + "::" + callee(convert) +
        "(ticks." + method(magnitude) + scale.getOperatorName() + digits(scale.getRhs()) + ")"
  )
}

/** The rejected case is a non-multiple of the grid spacing in nanoseconds. */
private predicate spacing(Function f, Expr e, string name, string wanted, string got) {
  exists(IfExpr guard, PrefixExpr negation, MethodCallExpr test, MethodCallExpr nanos |
    guard.getEnclosingCallable() = f and
    negation = guard.getCondition() and
    e = negation and
    test = negation.getExpr() and
    nanos = test.getReceiver() and
    binding(f, "offset") = initializer+(nanos.getReceiver()) and
    name = "spacing" and
    wanted = "!offset.subsec_nanos.is_multiple_of(100)" and
    got =
      negation.getOperatorName() + "offset." + method(nanos) + "." + method(test) + "(" +
        digits(test.getPositionalArgument(0)) + ")"
  )
}

/** The sign comes from the rounded value. Both arms apply the same absolute offset. */
private predicate direction(Function f, Expr e, string name, string wanted, string got) {
  exists(IfExpr branch, MethodCallExpr returned |
    returned = f.getBody().getTailExpr() and
    method(returned) = "ok_or" and
    branch = returned.getReceiver() and
    (
      exists(BinaryExpr sign |
        sign = branch.getCondition() and
        e = sign and
        binding(f, "ticks") = initializer+(sign.getLhs()) and
        name = "sign" and
        wanted = "ticks<0.0" and
        got = "ticks" + sign.getOperatorName() + digits(sign.getRhs())
      )
      or
      exists(MethodCallExpr op |
        (
          op = branch.getThen().getTailExpr() and
          name = "negative" and
          wanted = "base.checked_sub(offset)"
          or
          op = branch.getElse().(BlockExpr).getTailExpr() and
          name = "nonnegative" and
          wanted = "base.checked_add(offset)"
        ) and
        e = op and
        binding(f, "base") = initializer+(op.getReceiver()) and
        binding(f, "offset") = initializer+(op.getPositionalArgument(0)) and
        got = "base." + method(op) + "(offset)"
      )
    )
  )
}

from Function f, Expr e, string name, string wanted, string got
where
  capture(f) and
  (
    conversion(f, e, name, wanted, got)
    or
    spacing(f, e, name, wanted, got)
    or
    direction(f, e, name, wanted, got)
  )
select "cycle-" + name, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
