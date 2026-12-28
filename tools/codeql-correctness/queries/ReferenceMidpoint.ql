// SPDX-License-Identifier: GPL-2.0-only
/** Preserve odd half nanoseconds from the published midpoint through its tick encoding. */

import Roles

private string endpoint(Function f, Expr use) {
  inputAt(f, use, 0) and result = "lower"
  or
  inputAt(f, use, 1) and result = "upper"
}

/** Both parts must use the same checked upper-minus-lower width. */
private string widthPart(Function f, BinaryExpr part) {
  exists(MethodCallExpr width |
    width = checkedOperation(binding(f, "width")) and
    method(width) = "checked_sub" and
    endpoint(f, width.getReceiver()) = "upper" and
    endpoint(f, width.getPositionalArgument(0)) = "lower" and
    checkedBindingUse(f, part.getLhs(), "width") and
    result = "width" + part.getOperatorName() + part.getRhs().(LiteralExpr).getTextValue()
  )
}

private predicate midpoint(Function f, Expr e, string rule, string wanted, string got) {
  owner(f, "nevrotick-engine/src/relative.rs", "nevrotick_engine::relative::reference_from_bounds") and
  exists(StructExpr parts |
    callee(f.getBody().getTailExpr()) = "publish_reference" and
    parts = arg(f.getBody().getTailExpr(), 0) and
    (
      exists(MethodCallExpr whole |
        checkedBindingUse(f, parts.getFieldExpr("whole").getExpr(), "whole") and
        whole = checkedOperation(binding(f, "whole")) and
        e = whole and
        rule = "midpoint-whole" and
        wanted = "lower.checked_add(width/2)" and
        got =
          endpoint(f, whole.getReceiver()) + "." + method(whole) + "(" +
            widthPart(f, whole.getPositionalArgument(0)) + ")"
      )
      or
      e = parts.getFieldExpr("half").getExpr() and
      rule = "midpoint-half" and
      wanted = "width%2" and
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
