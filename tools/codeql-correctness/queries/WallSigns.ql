// SPDX-License-Identifier: GPL-2.0-only
/** Preserve the signed Unix displacement and the three scales used for NTP coordinates. */

import Roles

private string digits(Expr e) { result = e.(LiteralExpr).getTextValue().replaceAll("_", "") }

private predicate scale(Function f, Expr e, string rule, string wanted, string got) {
  exists(Const c |
    c.getLocation().getFile() = f.getLocation().getFile() and
    e = c.getBody() and
    (
      c.getName().getText() = "NTP_UNIX_OFFSET_SECONDS" and
      rule = "wall-epoch-seconds" and
      wanted = "2208988800" and
      got = digits(e)
      or
      c.getName().getText() = "NANOS_PER_SECOND" and
      rule = "wall-nanos-per-second" and
      wanted = "1000000000" and
      got = digits(e)
      or
      c.getName().getText() = "Q32_SCALE" and
      rule = "wall-q32-scale" and
      wanted = "1i128<<32" and
      exists(BinaryExpr shift |
        shift = e and
        got = digits(shift.getLhs()) + shift.getOperatorName() + digits(shift.getRhs())
      )
    )
  )
}

/** Observe the sign actually applied to the duration taken from this match arm. */
private predicate signedArm(MatchArm arm, Expr e, string rule, string wanted, string got) {
  exists(TupleStructPat pat, Variable v, CallExpr magnitude, string sign, string source |
    e = arm.getExpr() and
    pat = arm.getPat() and
    not arm.hasGuard() and
    (
      magnitude = e.(TryExpr).getExpr() and sign = ""
      or
      exists(MethodCallExpr op |
        op = checkedOperation(e) and
        magnitude = op.getReceiver().(TryExpr).getExpr() and
        sign = "." + method(op) + "()"
      )
    ) and
    v.getPat() = pat.getField(0) and
    v.isImmutable() and
    (
      pat.getPath().getText() = "Ok" and
      v = arg(magnitude, 0).(VariableReadAccess).getVariable() and
      rule = "wall-at-or-after" and
      wanted = "signed_nanoseconds(elapsed)" and
      source = "elapsed"
      or
      exists(MethodCallExpr duration |
        pat.getPath().getText() = "Err" and
        duration = arg(magnitude, 0) and
        v = duration.getReceiver().(VariableReadAccess).getVariable() and
        rule = "wall-before" and
        wanted = "signed_nanoseconds(earlier.duration()).checked_neg()" and
        source = "earlier." + method(duration) + "()"
      )
    ) and
    got = callee(magnitude) + "(" + source + ")" + sign
  )
}

from Function f, Expr e, string rule, string wanted, string got
where
  owner(f, "nevrotick-engine/src/measurement.rs", "nevrotick_engine::measurement::convert_wall") and
  (
    scale(f, e, rule, wanted, got)
    or
    exists(MatchExpr displacement, MethodCallExpr epoch |
      displacement = binding(f, "unix_nanoseconds") and
      displacement = initializer+(checkedOperation(binding(f, "nanoseconds")).getReceiver()) and
      displacement.getNumberOfArms() = 2 and
      epoch = displacement.getScrutinee() and
      epoch.getReceiver().(VariableReadAccess).getVariable().getParameter() = f.getParam(0) and
      (
        e = epoch and
        rule = "wall-unix-origin" and
        wanted = "wall.duration_since(UNIX_EPOCH)" and
        got = "wall." + method(epoch) + "(" + ident(epoch.getPositionalArgument(0)) + ")"
        or
        signedArm(displacement.getAnArm(), e, rule, wanted, got)
      )
    )
  )
  or
  owner(f, "nevrotick-engine/src/measurement.rs",
    "nevrotick_engine::measurement::signed_nanoseconds") and
  exists(MethodCallExpr mapped, CallExpr conversion, MethodCallExpr countOp |
    mapped = f.getBody().getTailExpr() and
    method(mapped) = "map_err" and
    conversion = mapped.getReceiver() and
    countOp = arg(conversion, 0) and
    e = countOp and
    countOp.getReceiver().(VariableReadAccess).getVariable().getParameter() = f.getParam(0) and
    rule = "wall-duration-unit" and
    wanted = "i128::try_from(as_nanos)" and
    got =
      conversion.getFunction().(PathExpr).getPath().getQualifier().getText() + "::" +
        callee(conversion) + "(" + method(countOp) + ")"
  )
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
