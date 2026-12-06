package roomscript;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import roomscript.Ast.*;
import roomscript.Lexer.T;
import roomscript.Lexer.Tok;

/** Transforme le texte d'un script en arbre (Ast.Program). */
final class Parser {
    static final Set<String> COMMANDS = Set.of("dire", "annoncer", "tp", "teleporter", "effet", "geler", "liberer",
            "expulser", "basculer", "etat", "deplacer", "log", "afficher", "parler", "marcher", "supprimer", "barre",
            "hud", "etiquette", "projectile", "menu", "verifier", "panneau", "voile", "flash", "secouer", "banniere", "son",
            "musique", "marcher_au_clic", "costume", "particules", "meteo", "ecran3d", "doom", "obscurite", "lumiere", "fresque", "peindre", "fresque_effacer");
    static final Set<String> RESERVED = Set.of("quand", "fin", "si", "alors", "sinon", "tant", "faire", "pour",
            "chaque", "dans", "repeter", "fois", "attendre", "stop", "sortir", "retour", "et", "ou", "non", "vrai",
            "faux", "rien", "local", "fonction");
    private static final Set<String> ASSIGN_OPS = Set.of("=", "+=", "-=");
    private static final Set<String> CMP_OPS = Set.of("==", "=", "!=", "<", ">", "<=", ">=");

    private final List<Tok> t;
    private int p = 0;

    private Parser(List<Tok> toks) {
        this.t = toks;
    }

    static Program parse(String src) {
        return new Parser(Lexer.lex(src, 1)).program();
    }

    // --- outils -------------------------------------------------------------------------------
    private Tok peek() {
        return t.get(p);
    }

    private Tok peek(int k) {
        return t.get(Math.min(p + k, t.size() - 1));
    }

    private Tok next() {
        Tok tok = t.get(p);
        if (p < t.size() - 1) p++;
        return tok;
    }

    private boolean at(String s) {
        return peek().is(s);
    }

    private boolean accept(String s) {
        if (at(s)) {
            next();
            return true;
        }
        return false;
    }

    private static String describe(Tok tok) {
        return switch (tok.t()) {
            case EOF -> "la fin du script";
            case NL -> "la fin de la ligne";
            case STR -> "un texte";
            case TAG -> "#" + tok.k();
            default -> "« " + tok.k() + " »";
        };
    }

    private ScriptError err(String msg) {
        return new ScriptError(peek().line(), msg + ", trouvé " + describe(peek()));
    }

    private void expect(String s) {
        if (!accept(s)) throw err("« " + s + " » attendu");
    }

    private void skipNl() {
        while (peek().t() == T.NL) next();
    }

    private void endLine() {
        if (peek().t() == T.NL) {
            next();
            return;
        }
        if (peek().t() == T.EOF) return;
        throw err("fin de ligne attendue");
    }

    private String ident() {
        Tok tok = peek();
        if (tok.t() != T.ID) throw err("un nom est attendu");
        if (RESERVED.contains(tok.k())) throw err("« " + tok.k() + " » est un mot réservé, pas un nom");
        next();
        return tok.s();
    }

    /** Unité de temps optionnelle après une durée : facteur vers les secondes. */
    private double unit() {
        Tok tok = peek();
        if (tok.t() != T.ID) return 1;
        switch (tok.k()) {
            case "s", "sec", "seconde", "secondes" -> {
                next();
                return 1;
            }
            case "ms" -> {
                next();
                return 0.001;
            }
            case "min", "minute", "minutes" -> {
                next();
                return 60;
            }
            default -> {
                return 1;
            }
        }
    }

    /** Un bloc d'instructions jusqu'à « fin » ou « sinon » (non consommés). */
    private List<Stmt> block(int startLine, String what) {
        if (++depth > MAX_DEPTH) throw err("script trop imbriqué (plus de " + MAX_DEPTH + " niveaux de parenthèses ou de blocs)");
        try {
            return block0(startLine, what);
        } finally {
            depth--;
        }
    }

    private List<Stmt> block0(int startLine, String what) {
        endLine();
        skipNl();
        List<Stmt> out = new ArrayList<>();
        while (!at("fin") && !at("sinon")) {
            if (peek().t() == T.EOF)
                throw new ScriptError(startLine, "« fin » manquant pour " + what + " commencé(e) ligne " + startLine);
            out.add(statement());
            skipNl();
        }
        return out;
    }

    private void fin() {
        expect("fin");
        endLine();
    }

    // --- programme ----------------------------------------------------------------------------
    private Program program() {
        List<Handler> handlers = new ArrayList<>();
        Map<String, Func> funcs = new LinkedHashMap<>();
        List<Stmt> init = new ArrayList<>();
        List<Test> tests = new ArrayList<>();
        List<String> imports = new ArrayList<>();
        skipNl();
        while (peek().t() != T.EOF) {
            if (at("test") && peek(1).t() == T.STR) {
                int line = next().line();
                String name = next().s();
                List<Stmt> body = block(line, "le test « " + name + " »");
                fin();
                tests.add(new Test(line, name, body));
            } else if (at("importer") && peek(1).t() == T.STR) {
                next();
                imports.add(Lexer.fold(next().s()));
                endLine();
            } else if (at("quand")) {
                handlers.add(quand());
            } else if (at("toutes") || (at("chaque") && peek(1).t() == T.NUM)) {
                int line = next().line();
                accept("les");
                Expr every = expr();
                double factor = unit();
                List<Stmt> body = block(line, "« toutes les »");
                fin();
                handlers.add(new Handler(line, Kind.TIMER, every, factor, body));
            } else if (at("au") && peek(1).is("demarrage")) {
                int line = next().line();
                next();
                List<Stmt> body = block(line, "« au démarrage »");
                fin();
                handlers.add(new Handler(line, Kind.DEMARRAGE, null, 1, body));
            } else if (at("fonction")) {
                int line = next().line();
                String name = ident();
                List<String> params = new ArrayList<>();
                expect("(");
                if (!at(")")) {
                    do params.add(ident()); while (accept(","));
                }
                expect(")");
                List<Stmt> body = block(line, "la fonction " + name);
                fin();
                if (funcs.put(name, new Func(line, name, params, body)) != null)
                    throw new ScriptError(line, "la fonction " + name + " existe déjà");
            } else {
                init.add(statement());
            }
            skipNl();
        }
        return new Program(handlers, funcs, init, tests, imports);
    }

    private Handler quand() {
        int line = next().line();
        Tok w = peek();
        if (w.t() != T.ID) throw err("un événement est attendu après « quand »");
        next();
        Kind kind;
        Expr arg = null;
        switch (w.k()) {
            case "entre" -> kind = Kind.ENTRE;
            case "sort" -> kind = Kind.SORT;
            case "marche" -> {
                kind = Kind.MARCHE;
                accept("sur");
                arg = expr();
            }
            case "quitte" -> {
                // « quand quitte vue3d » : le joueur aux commandes de DOOM se lève (Échap)
                if (peek().t() == T.ID && peek().k().equals("vue3d") && (peek(1).t() == T.NL || peek(1).t() == T.EOF)) {
                    next();
                    kind = Kind.QUITTE3D;
                } else {
                    kind = Kind.QUITTE;
                    arg = expr();
                }
            }
            case "clique" -> {
                accept("sur");
                // « quand clique case » : un clic sur n'importe quelle case du sol (cible = la case)
                if (peek().t() == T.ID && peek().k().equals("case") && (peek(1).t() == T.NL || peek(1).t() == T.EOF)) {
                    next();
                    kind = Kind.CLIQUE_CASE;
                } else {
                    kind = Kind.CLIQUE;
                    arg = expr();
                }
            }
            case "choisit" -> {
                kind = Kind.CHOISIT;
                if (peek().t() != T.NL && peek().t() != T.EOF) arg = expr();
            }
            case "touche" -> {
                kind = Kind.TOUCHE;
                if (peek().t() != T.NL && peek().t() != T.EOF) arg = expr();
            }
            case "peint" -> kind = Kind.PEINT;
            case "dit" -> {
                kind = Kind.DIT;
                if (peek().t() != T.NL && peek().t() != T.EOF) arg = expr();
            }
            default -> throw new ScriptError(w.line(), "événement inconnu « " + w.k()
                    + " » (possibles : entre, sort, marche sur, quitte, clique, dit, touche, choisit, peint, quitte vue3d)");
        }
        List<Stmt> body = block(line, "le « quand " + w.k() + " »");
        fin();
        return new Handler(line, kind, arg, 1, body);
    }

    // --- instructions -------------------------------------------------------------------------
    private Stmt statement() {
        Tok k = peek();
        int line = k.line();
        if (k.t() == T.ID) {
            switch (k.k()) {
                case "si" -> {
                    return ifStmt();
                }
                case "tant" -> {
                    next();
                    expect("que");
                    Expr cond = expr();
                    accept("faire");
                    List<Stmt> body = block(line, "le « tant que »");
                    fin();
                    return new While(line, cond, body);
                }
                case "pour" -> {
                    next();
                    if (accept("chaque")) {
                        String var = ident();
                        expect("dans");
                        Expr iter = expr();
                        accept("faire");
                        List<Stmt> body = block(line, "le « pour chaque »");
                        fin();
                        return new ForEach(line, var, iter, body);
                    }
                    String var = ident();
                    expect("de");
                    Expr from = expr();
                    expect("a");
                    Expr to = expr();
                    Expr step = accept("pas") ? expr() : null;
                    accept("faire");
                    List<Stmt> body = block(line, "le « pour »");
                    fin();
                    return new ForRange(line, var, from, to, step, body);
                }
                case "repeter" -> {
                    next();
                    Expr count = expr();
                    expect("fois");
                    List<Stmt> body = block(line, "le « répéter »");
                    fin();
                    return new Repeat(line, count, body);
                }
                case "attendre" -> {
                    next();
                    Expr amount = expr();
                    double factor = unit();
                    endLine();
                    return new Wait(line, amount, factor);
                }
                case "stop" -> {
                    next();
                    endLine();
                    return new Stop(line);
                }
                case "sortir" -> {
                    next();
                    endLine();
                    return new Break(line);
                }
                case "retour" -> {
                    next();
                    Expr value = (peek().t() == T.NL || peek().t() == T.EOF) ? null : expr();
                    endLine();
                    return new Return(line, value);
                }
                case "local" -> {
                    next();
                    String name = ident();
                    Expr value = accept("=") ? expr() : new Lit(line, null);
                    endLine();
                    return new Local(line, name, value);
                }
                default -> {}
            }
            if (Parser.COMMANDS.contains(k.k())) {
                Tok n1 = peek(1);
                boolean looksLikeAssign = n1.t() == T.OP && (ASSIGN_OPS.contains(n1.k()) || n1.k().equals(".")
                        || n1.k().equals("["));
                if (!looksLikeAssign) return command();
            }
        }

        // affectation : cible = valeur
        int save = p;
        if (k.t() == T.ID && !RESERVED.contains(k.k())) {
            Expr target = postfix();
            if (peek().t() == T.OP && ASSIGN_OPS.contains(peek().k())) {
                String op = next().k();
                if (!(target instanceof Var || target instanceof Get || target instanceof Index))
                    throw new ScriptError(line, "on ne peut pas affecter une valeur à ça");
                if (target instanceof Var v && RESERVED.contains(v.name()))
                    throw new ScriptError(line, "« " + v.name() + " » est un mot réservé");
                Expr value = expr();
                endLine();
                return new Assign(line, target, op, value);
            }
            p = save;
        }
        Expr e = expr();
        if (!(e instanceof Call)) {
            throw new ScriptError(line, "instruction incomprise : une valeur seule ne fait rien"
                    + (k.t() == T.ID ? " (« " + k.k() + " » n'est pas une commande connue)" : ""));
        }
        endLine();
        return new ExprStmt(line, e);
    }

    private Stmt command() {
        Tok name = next();
        List<Expr> args = new ArrayList<>();
        if (peek().t() != T.NL && peek().t() != T.EOF) {
            do args.add(expr()); while (accept(","));
        }
        endLine();
        String n = name.k().equals("teleporter") ? "tp" : name.k().equals("afficher") ? "log" : name.k();
        return new Cmd(name.line(), n, args);
    }

    private Stmt ifStmt() {
        int line = next().line();
        List<Expr> conds = new ArrayList<>();
        List<List<Stmt>> bodies = new ArrayList<>();
        conds.add(expr());
        accept("alors");
        if (peek().t() != T.NL && peek().t() != T.EOF) {
            // si cond alors <instruction> : sur une seule ligne, sans « fin »
            bodies.add(List.of(statement()));
            return new If(line, conds, bodies, List.of());
        }
        bodies.add(block(line, "le « si »"));
        List<Stmt> otherwise = List.of();
        while (at("sinon")) {
            int l2 = next().line();
            if (accept("si")) {
                conds.add(expr());
                accept("alors");
                bodies.add(block(l2, "le « sinon si »"));
            } else {
                otherwise = block(l2, "le « sinon »");
                break;
            }
        }
        fin();
        return new If(line, conds, bodies, otherwise);
    }

    // --- expressions --------------------------------------------------------------------------
    /** profondeur d'imbrication (expressions et blocs) : un script trop imbriqué est refusé, pas un plantage */
    private int depth;
    static final int MAX_DEPTH = 300;

    private Expr expr() {
        if (++depth > MAX_DEPTH) throw err("script trop imbriqué (plus de " + MAX_DEPTH + " niveaux de parenthèses ou de blocs)");
        try {
            return expr0();
        } finally {
            depth--;
        }
    }

    private Expr expr0() {
        Expr a = and();
        while (at("ou")) {
            int line = next().line();
            a = new Bin(line, "ou", a, and());
        }
        return a;
    }

    private Expr and() {
        Expr a = not();
        while (at("et")) {
            int line = next().line();
            a = new Bin(line, "et", a, not());
        }
        return a;
    }

    private Expr not() {
        if (++depth > MAX_DEPTH) throw err("script trop imbriqué (plus de " + MAX_DEPTH + " niveaux)");
        try {
            return not0();
        } finally {
            depth--;
        }
    }

    private Expr not0() {
        if (at("non")) {
            int line = next().line();
            return new Un(line, "non", not());
        }
        return cmp();
    }

    private Expr cmp() {
        Expr a = sum();
        Tok tok = peek();
        if (tok.t() == T.OP && CMP_OPS.contains(tok.k())) {
            next();
            return new Bin(tok.line(), tok.k().equals("=") ? "==" : tok.k(), a, sum());
        }
        if (tok.is("dans")) {
            next();
            return new Bin(tok.line(), "dans", a, sum());
        }
        if (tok.is("pas") && peek(1).is("dans")) {
            next();
            next();
            return new Un(tok.line(), "non", new Bin(tok.line(), "dans", a, sum()));
        }
        return a;
    }

    private Expr sum() {
        Expr a = term();
        while (at("+") || at("-")) {
            Tok op = next();
            a = new Bin(op.line(), op.k(), a, term());
        }
        return a;
    }

    private Expr term() {
        Expr a = unary();
        while (at("*") || at("/") || at("%")) {
            Tok op = next();
            a = new Bin(op.line(), op.k(), a, unary());
        }
        return a;
    }

    private Expr unary() {
        if (++depth > MAX_DEPTH) throw err("script trop imbriqué (plus de " + MAX_DEPTH + " niveaux)");
        try {
            return unary0();
        } finally {
            depth--;
        }
    }

    private Expr unary0() {
        if (at("-")) {
            int line = next().line();
            return new Un(line, "-", unary());
        }
        return postfix();
    }

    private Expr postfix() {
        Expr e = primary();
        while (true) {
            if (at(".")) {
                int line = next().line();
                Tok name = peek();
                if (name.t() != T.ID) throw err("un nom de propriété est attendu après le point");
                next();
                e = new Get(line, e, name.k());
            } else if (at("[")) {
                int line = next().line();
                Expr idx = expr();
                expect("]");
                e = new Index(line, e, idx);
            } else {
                return e;
            }
        }
    }

    private Expr primary() {
        Tok tok = peek();
        int line = tok.line();
        switch (tok.t()) {
            case NUM -> {
                next();
                return new Num(line, tok.n());
            }
            case STR -> {
                next();
                return string(tok);
            }
            case TAG -> {
                next();
                return new TagRef(line, tok.k());
            }
            case OP -> {
                if (accept("(")) {
                    Expr e = expr();
                    expect(")");
                    return e;
                }
                if (accept("[")) {
                    List<Expr> items = new ArrayList<>();
                    if (!at("]")) {
                        do items.add(expr()); while (accept(","));
                    }
                    expect("]");
                    return new ListLit(line, items);
                }
                if (accept("{")) {
                    // dictionnaire : {pv: 10, "nom": "Rex"}
                    List<String> keys = new ArrayList<>();
                    List<Expr> values = new ArrayList<>();
                    if (!at("}")) {
                        do {
                            if (at("}")) break; // virgule finale
                            Tok k = peek();
                            if (k.t() == T.ID) keys.add(k.s());
                            else if (k.t() == T.STR) keys.add(k.s());
                            else if (k.t() == T.NUM) keys.add(k.n() == Math.rint(k.n()) ? Long.toString((long) k.n()) : Double.toString(k.n()));
                            else throw err("un nom de clé est attendu dans { } (ex. {pv: 10, nom: \"Rex\"})");
                            next();
                            expect(":");
                            values.add(expr());
                        } while (accept(","));
                    }
                    expect("}");
                    return new DictLit(line, keys, values);
                }
                throw err("une valeur est attendue");
            }
            case ID -> {
                switch (tok.k()) {
                    case "vrai" -> {
                        next();
                        return new Lit(line, Boolean.TRUE);
                    }
                    case "faux" -> {
                        next();
                        return new Lit(line, Boolean.FALSE);
                    }
                    case "rien" -> {
                        next();
                        return new Lit(line, null);
                    }
                    default -> {}
                }
                if (RESERVED.contains(tok.k())) throw err("une valeur est attendue");
                next();
                if (at("(")) {
                    next();
                    List<Expr> args = new ArrayList<>();
                    if (!at(")")) {
                        do args.add(expr()); while (accept(","));
                    }
                    expect(")");
                    return new Call(line, tok.s(), args);
                }
                return new Var(line, tok.s());
            }
            default -> throw err("une valeur est attendue");
        }
    }

    /** Un texte, avec ses {expressions} interpolées. */
    private static Expr string(Tok tok) {
        String s = tok.k();
        if (s.indexOf('{') < 0) return new Str(tok.line(), restore(s));
        List<Expr> parts = new ArrayList<>();
        StringBuilder lit = new StringBuilder();
        int i = 0;
        while (i < s.length()) {
            char c = s.charAt(i);
            if (c != '{') {
                lit.append(c);
                i++;
                continue;
            }
            int depth = 1, j = i + 1;
            while (j < s.length() && depth > 0) {
                if (s.charAt(j) == '{') depth++;
                if (s.charAt(j) == '}') depth--;
                j++;
            }
            if (depth != 0) throw new ScriptError(tok.line(), "accolade fermante } manquante dans le texte");
            if (lit.length() > 0) {
                parts.add(new Str(tok.line(), restore(lit.toString())));
                lit.setLength(0);
            }
            String inner = s.substring(i + 1, j - 1);
            Parser sub = new Parser(Lexer.lex(inner, tok.line()));
            Expr e = sub.expr();
            sub.skipNl();
            if (sub.peek().t() != T.EOF) throw sub.err("dans {…} : fin attendue");
            parts.add(e);
            i = j;
        }
        if (lit.length() > 0) parts.add(new Str(tok.line(), restore(lit.toString())));
        return new Interp(tok.line(), parts);
    }

    private static String restore(String s) {
        return s.replace(Lexer.LBRACE, '{').replace(Lexer.RBRACE, '}');
    }
}
