// SPDX-License-Identifier: GPL-2.0-only
/** Check the Engine's seconds, dispersion and distance formulas at their named declarations. */

import Roles

/** The Q16 wire fields use seconds. QualityDistance owns the final distance formulas. */
private predicate equation(string consumer, string name, string wanted) {
  consumer = "precisions" and
  name = "combined_precision" and
  wanted = "assumptions.local_quantum+peer_precision"
  or
  consumer = "advertised_terms" and
  (
    name = "delay" and wanted = "f64::from(claims.root_delay)/65536.0"
    or
    name = "dispersion" and wanted = "f64::from(claims.root_dispersion)/65536.0"
    or
    name = "half" and wanted = "delay/2.0"
    or
    name = "distance" and wanted = "half+dispersion"
  )
  or
  consumer = "local_dispersion" and
  (
    name = "width" and wanted = "assumptions.frequency.upper()-assumptions.frequency.lower()"
    or
    name = "frequency_half_width" and wanted = "width/2.0"
    or
    name = "frequency_dispersion" and wanted = "frequency_half_width*local.seconds().abs()"
    or
    name = "peer_dispersion" and wanted = "capture_floor+frequency_dispersion"
  )
}

private string direct(Expr e) {
  result = ident(e)
  or
  result = ident(e.(FieldExpr).getContainer()) + "." + member(e)
}

private string operand(Expr e) {
  result = direct(e)
  or
  result = e.(LiteralExpr).getTextValue().replaceAll("_", "")
  or
  exists(Path path |
    path = e.(CallExpr).getFunction().(PathExpr).getPath() and
    result = path.getQualifier().getText() + "::" + path.getText() + "(" + direct(arg(e, 0)) + ")"
  )
  or
  exists(MethodCallExpr call |
    call = e and
    call.getArgList().getNumberOfArgs() = 0 and
    (
      result = direct(call.getReceiver()) + "." + method(call) + "()"
      or
      exists(MethodCallExpr inner |
        inner = call.getReceiver() and
        inner.getArgList().getNumberOfArgs() = 0 and
        result = direct(inner.getReceiver()) + "." + method(inner) + "()." + method(call) + "()"
      )
    )
  )
}

/** Observe both operations in the nested capture floor and the magnitude used for delay. */
private string floorCall(MethodCallExpr call) {
  result =
    operand(call.getReceiver()) + "." + method(call) + "(" + operand(call.getPositionalArgument(0)) +
      ")"
}

from Function f, Expr e, string consumer, string name, string wanted, string got
where
  owner(f, "nevrotick-engine/src/quality.rs", "nevrotick_engine::quality::" + consumer) and
  e.getEnclosingCallable() = f and
  (
    exists(CallExpr wrapper, BinaryExpr arithmetic |
      equation(consumer, name, wanted) and
      wrapper = binding(f, name).(TryExpr).getExpr() and
      callee(wrapper) = "finite" and
      arithmetic = arg(wrapper, 1) and
      e = arithmetic and
      got =
        operand(arithmetic.getLhs()) + arithmetic.getOperatorName() + operand(arithmetic.getRhs())
    )
    or
    consumer = "local_dispersion" and
    name = "capture_floor" and
    wanted =
      "combined_precision.max(assumptions.transmit_allowance.max(assumptions.receive_allowance))" and
    exists(MethodCallExpr outer |
      outer = binding(f, name) and
      e = outer and
      got =
        direct(outer.getReceiver()) + "." + method(outer) + "(" +
          floorCall(outer.getPositionalArgument(0)) + ")"
    )
    or
    consumer = "compute_quality" and
    name = "adjusted_delay" and
    wanted = "intervals.round_trip.seconds().abs().max(combined_precision)" and
    e = binding(f, name) and
    got = floorCall(e)
  )
select "quality-" + name, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), wanted, got
