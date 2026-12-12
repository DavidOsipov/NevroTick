/** A wait hint is a reporting interval. Only the timeout determines the phase deadline. */

import Roles

from Function f, Expr e, string rule, string wanted, string got
where
  (
    owner(f, "windows-platform/src/service.rs",
      "<windows_platform::service::ServiceLifecycle>::begin_pending") and
    (
      exists(MethodCallExpr deadline |
        deadline = checkedOperation(binding(f, "deadline")) and
        e = deadline.getPositionalArgument(0) and
        rule = "pending-deadline" and
        wanted = "checked_add:from_millis(timeout_ms)" and
        got = method(deadline) + ":" + callee(e) + "(" + member(arg(arg(e, 0), 0)) + ")"
      )
      or
      exists(StructExpr status |
        status.getEnclosingCallable() = f and
        status.getPath().getText() = "ServiceStatus" and
        e = status.getFieldExpr("wait_hint_ms").getExpr() and
        rule = "pending-hint" and
        wanted = "wait_hint_ms" and
        got = member(e)
      )
    )
    or
    owner(f, "windows-platform/src/scm.rs", "<windows_platform::scm::ScmStatus>::from_status") and
    wanted = ["checkpoint", "wait_hint_ms"] and
    rule = "scm-" + wanted and
    e = f.getBody().getTailExpr().(StructExpr).getFieldExpr(wanted).getExpr() and
    got = method(e)
  )
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
