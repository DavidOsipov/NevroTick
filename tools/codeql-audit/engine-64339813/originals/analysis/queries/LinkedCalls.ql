/** Check concrete caller and callee sites across both local dependencies. */
import rust

from Call c, Function target, string callerFile, int callerLine
where
  target = c.getStaticTarget() and target.hasBody() and
  callerFile = c.getLocation().getFile().getRelativePath() and
  callerLine = c.getLocation().getStartLine() and
  (
    callerFile = "crates/nevrotick-engine/src/relative.rs" and callerLine = 474
    or
    callerFile = "crates/nevrotick-engine/src/measurement.rs" and callerLine = [548, 549]
  )
select callerFile, callerLine, target.getLocation().getFile().getRelativePath(),
  target.getName().getText(), target.getName().getLocation().getStartLine()
order by callerLine
