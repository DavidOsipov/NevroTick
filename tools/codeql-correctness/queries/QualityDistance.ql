// SPDX-License-Identifier: GPL-2.0-only
/** Keep peer and root delays paired with their own dispersions through publication. */

import Roles

private predicate formula(string name, string wanted) {
  name = "root_delay" and wanted = "advertised_root_delay+adjusted_delay"
  or
  name = "root_dispersion" and wanted = "advertised_root_dispersion+peer_dispersion"
  or
  name = "half_delay" and wanted = "adjusted_delay/2.0"
  or
  name = "half_root_delay" and wanted = "root_delay/2.0"
  or
  name = "peer_distance" and wanted = "half_delay+peer_dispersion"
  or
  name = "root_distance" and wanted = "half_root_delay+root_dispersion"
  or
  name = "delay_minus_dispersion" and wanted = "adjusted_delay-peer_dispersion"
}

/** Resolve destructured returns by position even if the local names have been interchanged. */
private string component(Function f, Expr use) {
  exists(LetStmt parts, Variable v, CallExpr call |
    parts.getEnclosingCallable() = f and
    call = parts.getInitializer().(TryExpr).getExpr() and
    v = initializer*(use).(VariableReadAccess).getVariable() and
    v.isImmutable() and
    (
      callee(call) = "local_dispersion" and
      v.getPat() = parts.getPat().(TuplePat).getField(1) and
      result = "peer_dispersion"
      or
      callee(call) = "advertised_terms" and
      exists(int i |
        v.getPat() = parts.getPat().(SlicePat).getPat(i) and
        (
          i = 0 and result = "advertised_root_delay"
          or
          i = 1 and result = "advertised_root_dispersion"
        )
      )
    )
  )
}

/** Immutable aliases can copy a calculation, but a shadow cannot change its meaning. */
private string operand(Function f, Expr use) {
  result = component(f, use)
  or
  use.getEnclosingCallable() = f and result = use.(FloatLiteralExpr).getTextValue()
  or
  (result = "adjusted_delay" or formula(result, _)) and
  binding(f, result) = initializer+(use)
}

from Function f, Expr e, string rule, string wanted, string got
where
  owner(f, "nevrotick-engine/src/quality.rs", "nevrotick_engine::quality::compute_quality") and
  (
    exists(string name, CallExpr call, BinaryExpr op |
      formula(name, wanted) and
      rule = "quality-" + name and
      call = binding(f, name).(TryExpr).getExpr() and
      callee(call) = "finite" and
      e = arg(call, 1) and
      e = op and
      got = operand(f, op.getLhs()) + op.getOperatorName() + operand(f, op.getRhs())
    )
    or
    exists(StructExpr candidate, Expr tail |
      wanted = ["peer_distance", "root_distance"] and
      rule = "publish-" + wanted and
      tail = f.getBody().getTailExpr() and
      callee(tail) = "Ok" and
      not exists(ReturnExpr r | r.getEnclosingCallable() = f and not callee(r.getExpr()) = "Err") and
      candidate = initializer*(arg(tail, 0)) and
      candidate.getPath().getText() = "ComputedQuality" and
      e = candidate.getFieldExpr(wanted).getExpr() and
      got = operand(f, e)
    )
  )
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
