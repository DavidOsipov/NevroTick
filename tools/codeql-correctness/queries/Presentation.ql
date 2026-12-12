/** Current, stale and unknown reports have distinct UI semantics. Preserve endpoint labels. */

import Roles

from Function f, Expr e, string rule, string wanted, string got
where
  (
    owner(f, "nevrotick-ui/src/status_ui.rs",
      "<nevrotick_ui::status_ui::StatusView>::from_observation") and
    exists(MatchArm arm, string variant |
      arm.getEnclosingCallable() = f and
      (
        variant = arm.getPat().(TupleStructPat).getPath().getText() or
        variant = arm.getPat().(PathPat).getPath().getText()
      ) and
      (
        variant = "Current" and wanted = "true"
        or
        variant = ["Unknown", "Stale"] and wanted = "false"
      ) and
      rule = "current-" + variant and
      e = arm.getExpr().(StructExpr).getFieldExpr("current").getExpr() and
      got = e.(LiteralExpr).getTextValue()
    )
    or
    owner(f, "nevrotick-ui/src/status_ui.rs",
      "<nevrotick_ui::status_ui::StatusView>::has_current_report") and
    rule = "current-conjunction" and
    e = f.getBody().getTailExpr() and
    wanted = "current&&!" and
    exists(string sign |
      (
        if e.(BinaryExpr).getRhs() instanceof PrefixExpr
        then sign = e.(BinaryExpr).getRhs().(PrefixExpr).getOperatorName()
        else sign = ""
      ) and
      got = member(e.(BinaryExpr).getLhs()) + e.(BinaryExpr).getOperatorName() + sign
    )
    or
    wanted = ["label", "host"] and
    owner(f, "nevrotick-ui/src/model.rs", "<nevrotick_ui::model::SourcePreview>::" + wanted) and
    rule = "ui-" + wanted and
    accessor(f, e, wanted, got)
  )
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
