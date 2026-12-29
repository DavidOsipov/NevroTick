// SPDX-License-Identifier: GPL-2.0-only
/** Connect the named quality calculations to helper slots and the final ComputedQuality fields. */

import Roles

private predicate quality(Function f, string name) {
  name = ["precisions", "advertised_terms", "local_dispersion", "compute_quality"] and
  owner(f, "nevrotick-engine/src/quality.rs", "nevrotick_engine::quality::" + name)
}

/** A helper slot has a source calculation and a destination field in compute_quality. */
private predicate slot(string helper, int i, string source, string field) {
  helper = "precisions" and
  field = source and
  (
    i = 0 and source = "peer_precision"
    or
    i = 1 and source = "combined_precision"
  )
  or
  helper = "local_dispersion" and
  field = source and
  (
    i = 0 and source = "frequency_half_width"
    or
    i = 1 and source = "peer_dispersion"
  )
  or
  helper = "advertised_terms" and
  (
    i = 0 and source = "delay" and field = "advertised_root_delay"
    or
    i = 1 and source = "dispersion" and field = "advertised_root_dispersion"
    or
    i = 2 and source = "distance" and field = "advertised_distance"
  )
}

private predicate calculated(string field) {
  field =
    [
      "adjusted_delay", "root_delay", "root_dispersion", "peer_distance", "root_distance",
      "delay_minus_dispersion"
    ]
}

/** Resolve a destructured helper result by the original pattern position, even after renaming. */
private string fromHelper(Function f, Expr use) {
  quality(f, "compute_quality") and
  use.getEnclosingCallable() = f and
  exists(LetStmt declaration, Variable v, int i, string helper |
    declaration.getEnclosingCallable() = f and
    helper = callee(declaration.getInitializer().(TryExpr).getExpr()) and
    slot(helper, i, _, result) and
    v = initializer*(use).(VariableReadAccess).getVariable() and
    v.isImmutable() and
    (
      helper = "local_dispersion" and v.getPat() = declaration.getPat().(TuplePat).getField(i)
      or
      helper = ["precisions", "advertised_terms"] and
      v.getPat() = declaration.getPat().(SlicePat).getPat(i)
    )
  )
}

private string origin(Function f, Expr use) {
  use.getEnclosingCallable() = f and
  (
    result = fromHelper(f, use)
    or
    exists(string name |
      quality(f, name) and
      (
        slot(name, _, result, _)
        or
        name = "compute_quality" and calculated(result)
      ) and
      binding(f, result) = initializer+(use)
    )
  )
}

private predicate destination(Function f, Expr e, string rule, string wanted) {
  exists(string helper, int i, Expr returned |
    quality(f, helper) and
    slot(helper, i, wanted, _) and
    callee(f.getBody().getTailExpr()) = "Ok" and
    returned = arg(f.getBody().getTailExpr(), 0) and
    (e = returned.(ArrayExpr).getExpr(i) or e = returned.(TupleExpr).getField(i)) and
    rule = "quality-slot-" + wanted
  )
  or
  exists(StructExpr candidate |
    quality(f, "compute_quality") and
    candidate = binding(f, "candidate") and
    candidate.getPath().getText() = "ComputedQuality" and
    (calculated(wanted) or slot(_, _, _, wanted)) and
    // QualityDistance owns the two distance fields, including its shadow control.
    not wanted = ["peer_distance", "root_distance"] and
    e = candidate.getFieldExpr(wanted).getExpr() and
    rule = "quality-field-" + wanted
  )
}

/** Match the two publications by their original bindings in the caller. */
private predicate publish(Function f, Expr e, string rule, string wanted, string got) {
  owner(f, "nevrotick-engine/src/quality.rs", "nevrotick_engine::quality::evaluate_quality") and
  exists(StructExpr view, string name |
    callee(f.getBody().getTailExpr()) = "Ok" and
    view = arg(f.getBody().getTailExpr(), 0) and
    view.getPath().getText() = "ConditionalQuality" and
    (
      name = "computed" and wanted = "compute_quality"
      or
      name = "intervals" and wanted = "exact_intervals"
    ) and
    e = view.getFieldExpr(name).getExpr() and
    rule = "quality-publish-" + name and
    (
      if
        binding(f, name) = initializer+(e) and
        not exists(ReturnExpr r | r.getEnclosingCallable() = f and not callee(r.getExpr()) = "Err")
      then got = callee(binding(f, name).(TryExpr).getExpr())
      else got = "unverified publication"
    )
  )
}

/** Verify the final public projection independently of how the struct was filled. */
private predicate readback(Function f, Expr e, string rule, string wanted, string got) {
  exists(string name, string field, string groupName, FieldExpr groupExpr |
    (
      groupName = "computed" and
      (calculated(field) or slot(_, _, _, field)) and
      (if field = "frequency_half_width" then name = field else name = field + "_seconds")
      or
      groupName = "intervals" and
      (
        field = "local" and name = "local_interval"
        or
        field = "server" and name = "server_interval"
        or
        field = "round_trip" and name = "raw_round_trip"
      )
    ) and
    owner(f, "nevrotick-engine/src/quality.rs",
      "<nevrotick_engine::quality::ConditionalQuality>::" + name) and
    rule = "quality-get-" + field and
    wanted = groupName + "." + field and
    e = f.getBody().getTailExpr() and
    groupExpr = e.(FieldExpr).getContainer() and
    ident(groupExpr.getContainer()) = "self" and
    got = member(groupExpr) + "." + member(e)
  )
}

from Function f, Expr e, string rule, string wanted, string got
where
  publish(f, e, rule, wanted, got)
  or
  readback(f, e, rule, wanted, got)
  or
  destination(f, e, rule, wanted) and
  (if exists(origin(f, e)) then got = origin(f, e) else got = "unverified quality value")
  or
  quality(f, "compute_quality") and
  callee(f.getBody().getTailExpr()) = "Ok" and
  e = arg(f.getBody().getTailExpr(), 0) and
  (
    rule = "quality-return-value" and
    wanted = "candidate" and
    (if binding(f, "candidate") = initializer+(e) then got = wanted else got = "unverified result")
    or
    rule = "quality-return-path" and
    wanted = "tail success only" and
    (
      if
        exists(Function producer, ReturnExpr r |
          quality(producer, _) and
          producer.getLocation().getFile() = f.getLocation().getFile() and
          r.getEnclosingCallable() = producer and
          not callee(r.getExpr()) = "Err"
        )
      then got = "additional return requires review"
      else got = wanted
    )
  )
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
