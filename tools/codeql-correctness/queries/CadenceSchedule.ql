// SPDX-License-Identifier: GPL-2.0-only
/** Check cadence comparisons at repeated clock readings, due time and the exclusive cutoff. */

import Roles

private predicate cadence(Function f, string name) {
  f.getName().getText() = name and
  f.getLocation().getFile().getRelativePath() =
    ["", "healthy/", "faulty/"] + "crates/nevrotick-engine/src/address_round/cadence.rs"
}

/** Preserve the original tuple positions even when the pattern names are swapped. */
private string coordinate(Function f, Expr use) {
  exists(LetStmt declaration, Variable v, int i |
    declaration.getEnclosingCallable() = f and
    v = immutableVariable(use) and
    v.getPat() = declaration.getPat().(TuplePat).getField(i) and
    (
      i = 0 and result = "interval"
      or
      i = 1 and result = "due"
      or
      i = 2 and result = "cutoff"
    ) and
    (
      exists(PrefixExpr deref |
        cadence(f, "timing_rule") and
        deref = declaration.getInitializer() and
        deref.getOperatorName() = "*" and
        inputAt(f, deref.getExpr(), 0)
      )
      or
      exists(FieldExpr coordinates, FieldExpr timing |
        coordinates = declaration.getInitializer() and
        member(coordinates) = "coordinates" and
        timing = coordinates.getContainer() and
        member(timing) = "timing" and
        (
          cadence(f, "at_due") and inputAt(f, timing.getContainer(), 0)
          or
          cadence(f, "start_round_with_prepare") and
          member(timing.getContainer()) = "facts" and
          ident(timing.getContainer().(FieldExpr).getContainer()) = "claim"
        )
      )
    )
  )
}

/** Either a zero period or a nonpositive work window invalidates the schedule. */
private predicate timing(Function f, Expr e, string name, string wanted, string got) {
  cadence(f, "timing_rule") and
  exists(IfExpr branch, BinaryExpr rejection, MethodCallExpr zero, BinaryExpr ordering |
    branch.getEnclosingCallable() = f and
    rejection = branch.getCondition() and
    zero = rejection.getLhs() and
    ordering = rejection.getRhs() and
    (
      e = rejection and
      name = "rejection" and
      wanted = "interval.is_zero()||invalid_order" and
      got =
        coordinate(f, zero.getReceiver()) + "." + method(zero) + "()" + rejection.getOperatorName() +
          "invalid_order"
      or
      e = ordering and
      name = "order" and
      wanted = "due>=cutoff" and
      got =
        coordinate(f, ordering.getLhs()) + ordering.getOperatorName() +
          coordinate(f, ordering.getRhs())
    )
  )
}

/** Repeated clock readings are legal. Time equal to due is admitted, equality at cutoff is late. */
private predicate comparison(Function f, Expr e, string name, string wanted, string got) {
  exists(IfExpr branch, BinaryExpr test |
    branch.getEnclosingCallable() = f and
    test = branch.getCondition() and
    e = test and
    (
      cadence(f, "advance_to") and
      exists(MethodCallExpr read, FieldExpr reading |
        read = checkedOperation(binding(f, "current")) and
        method(read) = "get" and
        reading = read.getReceiver() and
        member(reading) = "reading" and
        member(reading.getContainer()) = "frame" and
        ident(reading.getContainer().(FieldExpr).getContainer()) = "self" and
        checkedBindingUse(f, test.getRhs(), "current")
      ) and
      exists(immutableVariable(test.getLhs()).getParameter()) and
      name = "advance" and
      wanted = "reading<current" and
      got = ident(test.getLhs()) + test.getOperatorName() + "current"
      or
      cadence(f, "at_due") and
      inputAt(f, test.getLhs(), 1) and
      name = "due" and
      wanted = "reading<due" and
      got = "reading" + test.getOperatorName() + coordinate(f, test.getRhs())
      or
      cadence(f, "start_round_with_prepare") and
      branch = binding(f, "preparation") and
      name = "cutoff" and
      wanted = "claim.reading>=cutoff" and
      got =
        ident(test.getLhs().(FieldExpr).getContainer()) + "." + member(test.getLhs()) +
          test.getOperatorName() + coordinate(f, test.getRhs())
    )
  )
}

from Function f, Expr e, string name, string wanted, string got
where timing(f, e, name, wanted, got) or comparison(f, e, name, wanted, got)
select "cadence-" + name, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), wanted, got
