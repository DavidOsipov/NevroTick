// SPDX-License-Identifier: GPL-2.0-only
/** Compare the history-worker tests' elapsed durations and emission age with their original inputs. */

import Roles

/** Only the two numerical test helpers and their paired examples are in scope. */
private predicate worker(Function f, string file, string name) {
  file = ["poll", "forecast"] and
  f.getName().getText() = name and
  f.getLocation().getFile().getRelativePath() =
    ["", "healthy/", "faulty/"] +
      "crates/nevrotick-engine/src/nts_ke_experiment/recovery/history_worker/" + file + ".rs"
}

private string getter(MethodCallExpr read) {
  read.getArgList().getNumberOfArgs() = 0 and
  result = "." + method(read) + "()"
}

/** Identify check_cutoff's sent instant and closed observation by argument position. */
private string instant(Function f, Expr e) {
  inputAt(f, e, 1) and result = "sent"
  or
  exists(MethodCallExpr read |
    read = e and
    inputAt(f, read.getReceiver(), 2) and
    result = "closed" + getter(read)
  )
}

/** A coordinate getter and its unit, or the original final chart coordinate. */
private string coordinate(Function f, Expr e) {
  exists(MethodCallExpr unit, MethodCallExpr read |
    unit = e and
    read = unit.getReceiver() and
    inputAt(f, read.getReceiver(), 2) and
    result = "closed" + getter(read) + getter(unit)
  )
  or
  binding(f, "last") = initializer+(e) and result = "last"
}

/** Keep the selected chart endpoint distinct from the input cutoff. */
private string chartEnd(Function f, MethodCallExpr unit) {
  exists(MethodCallExpr endpoint, MethodCallExpr domain, MethodCallExpr emission |
    endpoint = unit.getReceiver() and
    domain = endpoint.getReceiver() and
    emission = checkedOperation(domain.getReceiver()) and
    inputAt(f, emission.getReceiver(), 2) and
    result =
      "closed" + getter(emission) + ".ok_or(?)?" + getter(domain) + getter(endpoint) + getter(unit)
  )
}

/** Follow immutable copies back to the checked sum's duration and its nanosecond count. */
private string composed(Function f, MethodCallExpr op) {
  exists(CallExpr constructor, Path path, string countRole |
    checkedBindingUse(f, op.getReceiver(), "elapsed") and
    constructor = op.getPositionalArgument(0) and
    constructor.getArgList().getNumberOfArgs() = 1 and
    path = constructor.getFunction().(PathExpr).getPath() and
    countRole = ["after_close", "span"] and
    checkedBindingUse(f, arg(constructor, 0), countRole) and
    result =
      "elapsed." + method(op) + "(" + path.getQualifier().getText() + "::" + path.getText() + "(" +
        countRole + "))"
  )
}

private predicate poll(Function f, MethodCallExpr op, string rule, string wanted, string got) {
  worker(f, "poll", "check_cutoff") and
  (
    op = binding(f, "last") and
    rule = "poll-chart-end" and
    wanted = "closed.emission().ok_or(?)?.domain().end().nanoseconds()" and
    got = chartEnd(f, op)
    or
    exists(string name |
      op = checkedOperation(binding(f, name)) and
      op.getArgList().getNumberOfArgs() = 1 and
      rule = "poll-" + name and
      (
        (
          name = "after_close" and
          wanted =
            "closed.earliest_input_cutoff().nanoseconds().checked_sub(closed.closing_coordinate().nanoseconds())"
          or
          name = "span" and wanted = "last.checked_sub(closed.closing_coordinate().nanoseconds())"
        ) and
        got =
          coordinate(f, op.getReceiver()) + "." + method(op) + "(" +
            coordinate(f, op.getPositionalArgument(0)) + ")"
        or
        name = "elapsed" and
        wanted = "closed.checked_at().checked_duration_since(sent)" and
        got =
          instant(f, op.getReceiver()) + "." + method(op) + "(" +
            instant(f, op.getPositionalArgument(0)) + ")"
        or
        (
          name = "through" and wanted = "elapsed.checked_add(Duration::from_nanos(after_close))"
          or
          name = "inside" and wanted = "elapsed.checked_add(Duration::from_nanos(span))"
        ) and
        got = composed(f, op)
      )
    )
  )
}

/** The captured sample comes from the Some arm of the third parameter. */
private string agePoint(Function f, MethodCallExpr unit) {
  binding(f, "close") = initializer+(unit.getReceiver()) and result = "close" + getter(unit)
  or
  exists(LetStmt sample, TupleStructPat pat, FieldExpr field |
    sample.getEnclosingCallable() = f and
    inputAt(f, sample.getInitializer(), 2) and
    pat = sample.getPat() and
    pat.getPath().getText() = "Some" and
    field = unit.getReceiver() and
    immutableVariable(field.getContainer()).getPat() = pat.getField(0) and
    result = "source." + member(field) + getter(unit)
  )
}

private predicate emission(Function f, MethodCallExpr op, string rule, string wanted, string got) {
  worker(f, "forecast", "check_emission") and
  (
    rule = "emission-close" and
    op = binding(f, "close") and
    inputAt(f, op.getReceiver(), 0) and
    wanted = "decision.closing_coordinate()" and
    got = "decision" + getter(op)
    or
    rule = "emission-age" and
    op = checkedOperation(binding(f, "age")) and
    op.getArgList().getNumberOfArgs() = 1 and
    wanted = "close.nanoseconds().checked_sub(source.received.nanoseconds())" and
    got =
      agePoint(f, op.getReceiver()) + "." + method(op) + "(" +
        agePoint(f, op.getPositionalArgument(0)) + ")"
  )
}

from Function f, MethodCallExpr op, string rule, string wanted, string got
where poll(f, op, rule, wanted, got) or emission(f, op, rule, wanted, got)
select rule, op.getLocation().getFile().getRelativePath(), op.getLocation().getStartLine(),
  op.getLocation().getStartColumn(), wanted, got
