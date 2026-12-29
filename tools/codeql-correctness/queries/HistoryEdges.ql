// SPDX-License-Identifier: GPL-2.0-only
/** Keep the expiry and restart tests exactly one nanosecond either side of equality. */

import Roles

private predicate scenario(Function f, string test, MatchExpr choices, string origin) {
  exists(string file |
    f.getLocation().getFile().getRelativePath() =
      ["", "healthy/", "faulty/"] +
        "crates/nevrotick-engine/src/nts_ke_experiment/recovery/history_worker/" + file and
    choices.getNumberOfArms() = 3 and
    (
      test = "expiry" and
      file = "absence/expiry.rs" and
      f.getName().getText() = "exercise" and
      choices = binding(f, "leading").(TryExpr).getExpr().(MethodCallExpr).getReceiver() and
      ident(choices.getScrutinee()) = "trial" and
      origin = "through"
      or
      test = "restart" and
      file = "delay/continuity.rs" and
      f.getName().getText() = "history_worker_times_pair_restart_from_opener" and
      choices = binding(f, "start") and
      ident(choices.getScrutinee()) = "edge" and
      origin = "end"
    )
  )
}

/** Bind the branch label as well as the operation so swapped arms cannot pass. */
private predicate branch(string test, MatchExpr choices, string name, Expr value) {
  exists(MatchArm arm |
    arm = choices.getMatchArmList().getAnArm() and
    not arm.hasGuard() and
    value = arm.getExpr() and
    (
      test = "expiry" and
      arm.getPat() instanceof WildcardPat and
      name = "after" and
      arm = choices.getArm(2)
      or
      exists(Path p, string label |
        p = arm.getPat().(PathPat).getPath() and
        label = p.getQualifier().getText() + "::" + p.getText() and
        (
          test = "expiry" and
          (
            label = "Trial::Before" and name = "before"
            or
            label = "Trial::Equal" and name = "at"
          )
          or
          test = "restart" and
          (
            label = "Ordering::Less" and name = "before"
            or
            label = "Ordering::Equal" and name = "at"
            or
            label = "Ordering::Greater" and name = "after"
          )
        )
      )
    )
  )
}

from
  Function f, MatchExpr choices, string test, string origin, Expr e, string name, string wanted,
  string got
where
  scenario(f, test, choices, origin) and
  (
    exists(CallExpr tick, Path constructor |
      tick = binding(f, "tick") and
      e = tick and
      constructor = tick.getFunction().(PathExpr).getPath() and
      name = "tick" and
      wanted = "Duration::from_nanos(1)" and
      got =
        constructor.getQualifier().getText() + "::" + callee(tick) + "(" +
          arg(tick, 0).(LiteralExpr).getTextValue() + ")"
    )
    or
    branch(test, choices, name, e) and
    (
      name = "at" and
      (
        test = "expiry" and
        wanted = "Some(through)" and
        got = callee(e) + "(" + ident(arg(e, 0)) + ")"
        or
        test = "restart" and wanted = "end" and got = ident(e)
      )
      or
      exists(MethodCallExpr op |
        (
          test = "expiry" and op = e
          or
          test = "restart" and op = checkedOperation(e)
        ) and
        binding(f, "tick") = initializer+(op.getPositionalArgument(0)) and
        (
          name = "before" and wanted = origin + ".checked_sub(tick)"
          or
          name = "after" and wanted = origin + ".checked_add(tick)"
        ) and
        got = ident(op.getReceiver()) + "." + method(op) + "(tick)"
      )
    )
  )
select test + "-" + name, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), wanted, got
