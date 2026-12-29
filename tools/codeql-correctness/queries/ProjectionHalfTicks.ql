// SPDX-License-Identifier: GPL-2.0-only
/** Keep exact half-nanosecond origins through history projection and comparison. */

import Roles

private predicate inHistory(Function f, string name) {
  exists(string modulePath, string canonical |
    modulePath = "time_core::conditioned_fit::history" and
    (
      name = ["projection_ticks", "elapsed_seconds"] and canonical = modulePath + "::" + name
      or
      name = "project" and canonical = "<" + modulePath + "::ConditionedHistory>::project"
      or
      exists(string receiver |
        (
          name = "check_at" and receiver = "ProjectionWindow"
          or
          name = "measured_since" and receiver = "OriginalSeries"
          or
          name = "prepare_append" and receiver = "FixtureConditionedSource"
        ) and
        canonical = "<" + modulePath + "::agreement::" + receiver + ">::" + name
      )
    ) and
    owner(f, "time-core/src/conditioned_fit/history.rs", canonical)
  )
}

private string field(Expr e) { result = ident(e.(FieldExpr).getContainer()) + "." + member(e) }

/** Widen before doubling. One nanosecond spans exactly two half ticks. */
private string halfTicks(BinaryExpr scale) {
  exists(CallExpr widen, MethodCallExpr read, string origin |
    widen = scale.getLhs() and
    widen.getFunction().(PathExpr).getPath().getQualifier().getText() = "u128" and
    callee(widen) = "from" and
    read = arg(widen, 0) and
    (origin = ident(read.getReceiver()) or origin = field(read.getReceiver())) and
    result =
      origin + "." + method(read) + "()" + scale.getOperatorName() +
        scale.getRhs().(LiteralExpr).getTextValue()
  )
}

private predicate span(Function f, Expr e, string rule, string wanted, string got) {
  inHistory(f, "projection_ticks") and
  (
    exists(MethodCallExpr op |
      op = checkedOperation(binding(f, "ticks")) and
      e = op and
      rule = "elapsed" and
      wanted = "(at.nanoseconds()*2).checked_sub(newest_half_ns)" and
      got =
        "(" + halfTicks(op.getReceiver().(ParenExpr).getExpr()) + ")." + method(op) + "(" +
          ident(op.getPositionalArgument(0)) + ")"
    )
    or
    exists(BinaryExpr cutoff |
      cutoff = any(IfExpr branch).getCondition() and
      cutoff.getEnclosingCallable() = f and
      e = cutoff and
      rule = "horizon" and
      wanted = "ticks>horizon.nanoseconds()*2" and
      got = ident(cutoff.getLhs()) + cutoff.getOperatorName() + halfTicks(cutoff.getRhs())
    )
  )
}

/** The elapsed span is a nonnegative rational count of half ticks per second. */
private predicate seconds(Function f, Expr e, string rule, string wanted, string got) {
  inHistory(f, "elapsed_seconds") and
  (
    e = binding(f, "denominator").(TryExpr).getExpr().(MethodCallExpr).getReceiver() and
    e.(CallExpr).getFunction().(PathExpr).getPath().getQualifier().getText() = "NonZeroU64" and
    rule = "denominator" and
    wanted = "new(REFERENCE_DENOMINATOR)" and
    got = callee(e) + "(" + ident(arg(e, 0)) + ")"
    or
    e = f.getBody().getTailExpr().(MethodCallExpr).getReceiver() and
    e.(CallExpr).getFunction().(PathExpr).getPath().getQualifier().getText() =
      "RoundedRationalSeconds" and
    arg(e, 0).(PathExpr).getPath().getQualifier().getText() = "RationalSign" and
    rule = "seconds" and
    wanted = "new(Positive,ticks,denominator)" and
    got = callee(e) + "(" + ident(arg(e, 0)) + "," + ident(arg(e, 1)) + "," + ident(arg(e, 2)) + ")"
  )
}

/** Both consumers convert their own span, measured from the newest exact midpoint. */
private predicate projection(Function f, Expr e, string rule, string wanted, string got) {
  inHistory(f, "project") and
  (
    e = binding(f, "ticks").(TryExpr).getExpr() and
    rule = "anchor" and
    wanted = "projection_ticks(reference_ticks(newest),at,horizon)" and
    got =
      callee(e) + "(" + callee(arg(e, 0)) + "(" + ident(arg(arg(e, 0), 0)) + ")," + ident(arg(e, 1))
        + "," + ident(arg(e, 2)) + ")"
    or
    e = binding(f, "elapsed").(TryExpr).getExpr() and
    rule = "conversion" and
    wanted = "elapsed_seconds(ticks)" and
    got = callee(e) + "(" + ident(arg(e, 0)) + ")"
  )
  or
  inHistory(f, "check_at") and
  (
    e = binding(f, "ticks").(TryExpr).getExpr().(MethodCallExpr).getReceiver() and
    rule = "closing" and
    wanted = "projection_ticks(self.newest_half_ns,closing,self.horizon)" and
    got = callee(e) + "(" + field(arg(e, 0)) + "," + ident(arg(e, 1)) + "," + field(arg(e, 2)) + ")"
    or
    exists(MethodCallExpr age, CallExpr duration |
      age =
        binding(f, "distance")
            .(TryExpr)
            .getExpr()
            .(MethodCallExpr)
            .getReceiver()
            .(MethodCallExpr)
            .getReceiver() and
      duration = age.getReceiver() and
      e = age and
      rule = "age" and
      wanted = "elapsed_seconds(ticks).and_then(age_interval)" and
      got =
        callee(duration) + "(" + ident(arg(duration, 0)) + ")." + method(age) + "(" +
          ident(age.getPositionalArgument(0)) + ")"
    )
  )
}

/** A midpoint may equal either end of the original path-to-receive interval. */
private predicate midpoint(Function f, Expr e, string rule, string wanted, string got) {
  inHistory(f, "measured_since") and
  exists(MethodCallExpr test, BinaryExpr cmp, IndexExpr sample |
    test = f.getBody().getTailExpr() and
    method(test) = "is_none_or" and
    cmp = test.getPositionalArgument(0).(ClosureExpr).getClosureBody().(BlockExpr).getTailExpr() and
    sample = arg(cmp.getLhs(), 0).(RefExpr).getExpr() and
    e = cmp and
    rule = "first-midpoint" and
    wanted = "reference_ticks(&series.rows[0])>=bound.nanoseconds()*2" and
    got =
      callee(cmp.getLhs()) + "(&" + field(sample.getBase()) + "[" +
        sample.getIndex().(LiteralExpr).getTextValue() + "])" + cmp.getOperatorName() +
        halfTicks(cmp.getRhs())
  )
  or
  inHistory(f, "prepare_append") and
  exists(BinaryExpr pair, BinaryExpr lo, BinaryExpr hi |
    pair.getEnclosingCallable() = f and
    lo = pair.getLhs() and
    hi = pair.getRhs() and
    e = pair and
    rule = "bounds" and
    wanted =
      "reference_ticks(&row)<self.path_start.nanoseconds()*2||received.nanoseconds()*2<reference_ticks(&row)" and
    got =
      callee(lo.getLhs()) + "(&" + ident(arg(lo.getLhs(), 0).(RefExpr).getExpr()) + ")" +
        lo.getOperatorName() + halfTicks(lo.getRhs()) + pair.getOperatorName() +
        halfTicks(hi.getLhs()) + hi.getOperatorName() + callee(hi.getRhs()) + "(&" +
        ident(arg(hi.getRhs(), 0).(RefExpr).getExpr()) + ")"
  )
}

from Function f, Expr e, string rule, string wanted, string got
where
  span(f, e, rule, wanted, got) or
  seconds(f, e, rule, wanted, got) or
  projection(f, e, rule, wanted, got) or
  midpoint(f, e, rule, wanted, got)
select "projection-" + rule, e.getLocation().getFile().getRelativePath(),
  e.getLocation().getStartLine(), e.getLocation().getStartColumn(), wanted, got
