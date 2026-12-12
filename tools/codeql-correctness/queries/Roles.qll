/** Shared structural selectors. Each query emits evidence even on a healthy candidate. */

import rust

/** Restrict a role to the exact consumer. Control crates mirror these module paths. */
predicate owner(Function f, string path, string canonical) {
  f.getCanonicalPath() = canonical and
  f.getLocation().getFile().getRelativePath() =
    ["", "healthy/", "faulty/", "regression/"] + "crates/" + path
}

/** Get the initializer of a direct, named local in the consumer. */
Expr binding(Function f, string name) {
  exists(LetStmt s |
    s.getEnclosingCallable() = f and
    name = s.getPat().(IdentPat).getName().getText() and
    result = s.getInitializer()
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
