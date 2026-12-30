/** Exact time arithmetic roles, deliberately excluding test and auxiliary roots. */
import rust

predicate engineBody(Function f, string file, string path) {
  f.hasBody() and
  f.getLocation().getFile().getRelativePath() = "crates/nevrotick-engine/src/" + file + ".rs" and
  f.getCanonicalPath() = path
}

predicate difference(Function f) {
  engineBody(f, "relative", "nevrotick_engine::relative::reference_difference")
}

predicate ticks(Function f, Call c, string name) {
  difference(f) and
  c.getEnclosingCallable() = f and
  engineBody(c.getStaticTarget(), "relative", "nevrotick_engine::relative::reference_ticks") and
  exists(LetStmt s |
    s.getInitializer() = c and
    name = s.getPat().(IdentPat).getName().getText()
  )
}
