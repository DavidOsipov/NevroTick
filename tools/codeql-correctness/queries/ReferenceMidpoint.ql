// SPDX-License-Identifier: GPL-2.0-only
/** Preserve odd half nanoseconds from the published midpoint through its tick encoding. */

import Roles

private string endpoint(Function f, Expr use) {
  inputAt(f, use, 0) and result = "lower"
  or
  inputAt(f, use, 1) and result = "upper"
}

/** Report the width operation separately and trace each use to that immutable binding. */
private string widthPart(Function f, BinaryExpr part) {
  part.getEnclosingCallable() = f and
  exists(string origin |
    (
      if checkedBindingUse(f, part.getLhs(), "width")
      then origin = "width"
      else origin = "unverified width"
    ) and
    result = origin + part.getOperatorName() + part.getRhs().(LiteralExpr).getTextValue()
  )
}

private predicate midpoint(Function f, Expr e, string rule, string wanted, string got) {
  owner(f, "nevrotick-engine/src/relative.rs", "nevrotick_engine::relative::reference_from_bounds") and
  exists(StructExpr parts, CallExpr publish |
    publish = f.getBody().getTailExpr() and
    callee(publish) = "publish_reference" and
    parts = arg(publish, 0) and
    parts.getPath().getText() = "MidpointParts" and
    (
      exists(MethodCallExpr width |
        rule = "midpoint-width" and
        wanted = "upper.checked_sub(lower)" and
        width = checkedOperation(binding(f, "width")) and
        e = width and
        got =
          endpoint(f, width.getReceiver()) + "." + method(width) + "(" +
            endpoint(f, width.getPositionalArgument(0)) + ")"
      )
      or
      exists(MethodCallExpr whole |
        rule = "midpoint-whole" and
        wanted = "lower.checked_add(width/2)" and
        checkedBindingUse(f, parts.getFieldExpr("whole").getExpr(), "whole") and
        whole = checkedOperation(binding(f, "whole")) and
        e = whole and
        got =
          endpoint(f, whole.getReceiver()) + "." + method(whole) + "(" +
            widthPart(f, whole.getPositionalArgument(0)) + ")"
      )
      or
      rule = "midpoint-half" and
      wanted = "width%2" and
      e = parts.getFieldExpr("half").getExpr() and
      got = widthPart(f, e)
    )
  )
}

/** Widen each part of the supplied reference before scaling or addition. */
private string widened(Function f, CallExpr conversion) {
  exists(FieldExpr field |
    field = arg(conversion, 0) and
    inputAt(f, field.getContainer(), 0) and
    result =
      conversion.getFunction().(PathExpr).getPath().getQualifier().getText() + "::" +
        callee(conversion) + "(" + member(field) + ")"
  )
}

private predicate ticks(Function f, Expr e, string rule, string wanted, string got) {
  owner(f, "nevrotick-engine/src/relative.rs", "nevrotick_engine::relative::reference_ticks") and
  exists(BinaryExpr total, BinaryExpr product |
    e = f.getBody().getTailExpr() and
    total = e and
    product = total.getLhs() and
    rule = "reference-ticks" and
    wanted = "u128::from(whole_ns)*2+u128::from(half)" and
    got =
      widened(f, product.getLhs()) + product.getOperatorName() +
        product.getRhs().(LiteralExpr).getTextValue() + total.getOperatorName() +
        widened(f, total.getRhs())
  )
}

from Function f, Expr e, string rule, string wanted, string got
where
  (midpoint(f, e, rule, wanted, got) or ticks(f, e, rule, wanted, got)) and
  not exists(ReturnExpr r | r.getEnclosingCallable() = f and not callee(r.getExpr()) = "Err")
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
