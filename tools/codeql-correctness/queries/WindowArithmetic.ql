// SPDX-License-Identifier: GPL-2.0-only
/** Check window median selection and the terms that turn distances into variance divisors. */

import Roles

private string atom(Expr e) {
  result = ident(e)
  or
  result = e.(LiteralExpr).getTextValue().replaceAll("_", "")
  or
  result = "*" + ident(e.(PrefixExpr).getExpr()) and e.(PrefixExpr).getOperatorName() = "*"
}

private string simple(BinaryExpr e) {
  result = atom(e.getLhs()) + e.getOperatorName() + atom(e.getRhs())
}

private string slot(IndexExpr e) {
  exists(string index |
    (index = atom(e.getIndex()) or index = simple(e.getIndex())) and
    result = ident(e.getBase()) + "[" + index + "]"
  )
}

private Expr finiteValue(TryExpr checked) {
  callee(checked.getExpr()) = "finite_result" and result = arg(checked.getExpr(), 0)
}

private predicate median(Function f, Expr e, string name, string wanted, string got) {
  exists(IfExpr choice |
    choice = binding(f, "median") and
    (
      name = "parity" and
      wanted = "count.is_multiple_of(2)" and
      exists(MethodCallExpr test |
        e = test and
        test = choice.getCondition() and
        got =
          ident(test.getReceiver()) + "." + method(test) + "(" + atom(test.getPositionalArgument(0))
            + ")"
      )
      or
      name = "sum" and
      wanted = "ordered_window[middle-1]+ordered_window[middle]" and
      exists(BinaryExpr addition |
        e = addition and
        addition = finiteValue(binding(f, "sum")) and
        got = slot(addition.getLhs()) + addition.getOperatorName() + slot(addition.getRhs())
      )
      or
      name = "even" and
      wanted = "sum*0.5" and
      e = finiteValue(choice.getThen().getTailExpr()) and
      got = simple(e)
      or
      name = "odd" and
      wanted = "ordered_window[middle]" and
      e = choice.getElse().(BlockExpr).getTailExpr() and
      got = slot(e)
    )
  )
}

private predicate term(string name, string wanted) {
  name = "difference" and wanted = "median-minimum"
  or
  name = "raw_spread" and wanted = "difference/SD_TO_DISTANCE_RATIO"
  or
  name = "threshold" and wanted = "minimum+local_precision_seconds"
  or
  name = "excess" and wanted = "*distance-threshold"
  or
  name = "ratio" and wanted = "excess/spread"
  or
  name = "increment" and wanted = "1.0+ratio"
}

from Function f, Expr e, string name, string wanted, string got
where
  owner(f, "time-core/src/window_variance.rs",
    "<time_core::window_variance::WindowVarianceDivisors>::derive") and
  (
    exists(Const c |
      c.getLocation().getFile() = f.getLocation().getFile() and
      c.getName().getText() = "SD_TO_DISTANCE_RATIO" and
      e = c.getBody() and
      name = "sd-ratio" and
      wanted = "0.7" and
      got = atom(e)
    )
    or
    name = "minimum" and wanted = "ordered_window[0]" and e = binding(f, name) and got = slot(e)
    or
    name = "middle" and wanted = "count/2" and e = binding(f, name) and got = simple(e)
    or
    median(f, e, name, wanted, got)
    or
    term(name, wanted) and e = finiteValue(binding(f, name)) and got = simple(e)
    or
    exists(BinaryExpr write |
      write.getEnclosingCallable() = f and
      write.getOperatorName() = "=" and
      atom(write.getLhs()) = "*divisor" and
      e = finiteValue(write.getRhs()) and
      name = "square" and
      wanted = "increment*increment" and
      got = simple(e)
    )
  )
select "window-" + name, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), wanted, got
