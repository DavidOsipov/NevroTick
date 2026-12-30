/** Confirm distinct parameter and argument locations and two different timeline owners. */
import EngineModel

from string role, string label, string path, int line
where
  exists(Function f, int index |
    difference(f) and index = [0, 1] and role = "input" and label = index.toString() and
    path = f.getCanonicalPath() and line = f.getParam(index).getLocation().getStartLine()
  )
  or
  exists(Function f, Call c |
    ticks(f, c, label) and role = "ticks" and path = c.getStaticTarget().getCanonicalPath() and
    line = c.getPositionalArgument(0).getLocation().getStartLine()
  )
  or
  exists(Function f, Call c |
    role = "midpoint" and
    (
      engineBody(f, "relative", "<nevrotick_engine::relative::ExperimentalRelativeMeasurement>::new") or
      engineBody(f, "session", "<nevrotick_engine::session::AcquisitionReport>::reference_at")
    ) and c.getEnclosingCallable() = f and
    engineBody(c.getStaticTarget(), "relative", "nevrotick_engine::relative::reference_from_instants") and
    path = f.getCanonicalPath() and label = c.getStaticTarget().getCanonicalPath() and
    line = c.getLocation().getStartLine()
  )
  or
  exists(Function f, MatchArm arm, int i |
    engineBody(f, "series", "<nevrotick_engine::series::SeriesReport>::checked_done_elapsed_ns") and
    role = "elapsed" and i = [0, 1] and
    arm = f.getBody().getTailExpr().(MatchExpr).getArm(i) and
    (label = arm.getExpr().(CallExpr).getFunction().(PathExpr).getPath().getText() or
     label = arm.getExpr().(PathExpr).getPath().getText()) and
    path = f.getCanonicalPath() and line = arm.getLocation().getStartLine()
  )
select role, label, path, line
order by role, line
