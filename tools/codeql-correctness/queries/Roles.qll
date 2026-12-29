/** Shared structural selectors. Each query emits evidence even on a healthy candidate. */

import rust

/** Restrict a role to the exact consumer. Control crates mirror these module paths. */
predicate owner(Function f, string path, string canonical) {
  f.getCanonicalPath() = canonical and
  f.getLocation().getFile().getRelativePath() =
    [
        "", "healthy/", "faulty/", "regression/", "shadow-final/", "shadow-intermediate/",
        "shadow-final-checked/", "shadow-intermediate-checked/", "timestamp-reassigned/",
        "timestamp-copy/", "capture-swap/", "capture-shadow/", "capture-shadow-checked/",
        "scale-value/", "tick-origin/", "tick-sign/", "midpoint-shadow/", "distance-shadow/",
        "distance-terms/", "interval-swap/", "fit-shadow/", "fit-reset/", "lift-swap/", "negation/"
      ] + "crates/" + path
}

/** Recognize a simple declaration in the bounded canonical consumer. */
private predicate namedDeclaration(LetStmt s, Function f, string name) {
  s.getEnclosingCallable() = f and
  name = s.getPat().(IdentPat).getName().getText()
}

/** The first declaration owns the role; a later checked shadow is not that calculation. */
Expr binding(Function f, string name) {
  exists(LetStmt designated |
    namedDeclaration(designated, f, name) and
    not exists(LetStmt earlier |
      namedDeclaration(earlier, f, name) and
      (
        earlier.getLocation().getStartLine() < designated.getLocation().getStartLine()
        or
        earlier.getLocation().getStartLine() = designated.getLocation().getStartLine() and
        earlier.getLocation().getStartColumn() < designated.getLocation().getStartColumn()
      )
    ) and
    result = designated.getInitializer()
  )
}

/** Only a resolved, immutable local read preserves the original initializer at the use. */
Expr initializer(Expr use) {
  exists(Variable v |
    v = use.(VariableReadAccess).getVariable() and
    v.isImmutable() and
    result = v.getLetStmt().getInitializer()
  )
}

/** Include the read itself and immutable aliases, stopping at any computed value. */
Variable immutableVariable(Expr use) {
  result = initializer*(use).(VariableReadAccess).getVariable() and
  result.isImmutable()
}

/** Resolve the immutable input parameter by position, including through local copies. */
predicate inputAt(Function f, Expr use, int i) {
  immutableVariable(use).getParameter() = f.getParam(i)
}

/** A copy must resolve to the designated initializer, never a later checked transformation. */
predicate checkedBindingUse(Function f, Expr use, string name) {
  exists(Expr origin |
    origin = binding(f, name) and
    exists(checkedOperation(origin)) and
    origin = initializer+(use)
  )
}

string ident(Expr e) { result = e.(PathExpr).getPath().getText() }

string member(Expr e) { result = e.(FieldExpr).getIdentifier().getText() }

string method(Expr e) { result = e.(MethodCallExpr).getIdentifier().getText() }

string callee(Expr e) { result = ident(e.(CallExpr).getFunction()) }

Expr arg(Expr e, int i) { result = e.(CallExpr).getSyntacticPositionalArgument(i) }

/** Resolve the checked operation beneath the existing .ok_or(...)? conversion. */
MethodCallExpr checkedOperation(Expr e) {
  exists(MethodCallExpr conversion |
    conversion = e.(TryExpr).getExpr() and
    method(conversion) = "ok_or" and
    result = conversion.getReceiver()
  )
}

/** Expected accessor and observed direct field (including the reference form). */
predicate accessor(Function f, Expr e, string expected, string actual) {
  expected = f.getName().getText() and
  (e = f.getBody().getTailExpr() or e = f.getBody().getTailExpr().(RefExpr).getExpr()) and
  ident(e.(FieldExpr).getContainer()) = "self" and
  actual = member(e)
}
