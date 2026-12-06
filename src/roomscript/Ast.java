package roomscript;

import java.util.List;
import java.util.Map;

/** L'arbre d'un script. */
final class Ast {
    private Ast() {}

    interface Expr {
        int line();
    }

    record Num(int line, double v) implements Expr {}
    record Str(int line, String v) implements Expr {}
    record Interp(int line, List<Expr> parts) implements Expr {}
    record Lit(int line, Object v) implements Expr {}
    record Var(int line, String name) implements Expr {}
    record TagRef(int line, String name) implements Expr {}
    record ListLit(int line, List<Expr> items) implements Expr {}
    record DictLit(int line, List<String> keys, List<Expr> values) implements Expr {}
    record Bin(int line, String op, Expr a, Expr b) implements Expr {}
    record Un(int line, String op, Expr a) implements Expr {}
    record Get(int line, Expr obj, String name) implements Expr {}
    record Index(int line, Expr obj, Expr idx) implements Expr {}
    record Call(int line, String name, List<Expr> args) implements Expr {}

    interface Stmt {
        int line();
    }

    record Assign(int line, Expr target, String op, Expr value) implements Stmt {}
    record Local(int line, String name, Expr value) implements Stmt {}
    record If(int line, List<Expr> conds, List<List<Stmt>> bodies, List<Stmt> otherwise) implements Stmt {}
    record While(int line, Expr cond, List<Stmt> body) implements Stmt {}
    record ForEach(int line, String var, Expr iter, List<Stmt> body) implements Stmt {}
    record ForRange(int line, String var, Expr from, Expr to, Expr step, List<Stmt> body) implements Stmt {}
    record Repeat(int line, Expr count, List<Stmt> body) implements Stmt {}
    record Wait(int line, Expr amount, double factor) implements Stmt {}
    record Stop(int line) implements Stmt {}
    record Break(int line) implements Stmt {}
    record Return(int line, Expr value) implements Stmt {}
    record Cmd(int line, String name, List<Expr> args) implements Stmt {}
    record ExprStmt(int line, Expr e) implements Stmt {}

    enum Kind { ENTRE, SORT, MARCHE, QUITTE, CLIQUE, CLIQUE_CASE, DIT, TOUCHE, CHOISIT, TIMER, DEMARRAGE, QUITTE3D, PEINT }

    record Handler(int line, Kind kind, Expr arg, double factor, List<Stmt> body) {}

    record Func(int line, String name, List<String> params, List<Stmt> body) {}

    record Test(int line, String name, List<Stmt> body) {}

    record Program(List<Handler> handlers, Map<String, Func> funcs, List<Stmt> init, List<Test> tests, List<String> imports) {
        Program(List<Handler> handlers, Map<String, Func> funcs, List<Stmt> init) {
            this(handlers, funcs, init, List.of(), List.of());
        }
    }
}
