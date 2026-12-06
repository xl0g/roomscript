package roomscript;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import roomscript.Ast.*;

/**
 * Vérification d'un script sans le lancer : fonctions et commandes inconnues, variables jamais définies (fautes de
 * frappe), tags absents de la room, nombre d'arguments, variables d'événement utilisées au mauvais endroit.
 */
final class Checker {
    record Diag(int line, boolean error, String msg) {
        @Override
        public String toString() {
            return "ligne " + line + " : " + msg;
        }
    }

    /** Les propriétés des joueurs et des bots qu'un script ne peut pas changer. */
    static final Set<String> RESERVEES = Set.of("nom", "id", "x", "y", "case", "present", "la", "vivant", "bouge", "look", "costume");
    static final Set<String> SPECIALS = Set.of("moi", "furni", "message", "cible", "touche", "choix", "choix_texte",
            "menu_id", "joueurs", "pixel_x", "pixel_y", "pixel_couleur");
    private static final Map<String, Integer> MIN_ARGS = Map.ofEntries(Map.entry("dire", 1), Map.entry("annoncer", 1),
            Map.entry("parler", 1), Map.entry("tp", 1), Map.entry("marcher", 1), Map.entry("effet", 1),
            Map.entry("basculer", 1), Map.entry("etat", 2), Map.entry("deplacer", 2), Map.entry("supprimer", 1),
            Map.entry("barre", 1), Map.entry("etiquette", 1), Map.entry("projectile", 2), Map.entry("menu", 3),
            Map.entry("verifier", 1), Map.entry("panneau", 2), Map.entry("voile", 1), Map.entry("banniere", 1),
            Map.entry("son", 1), Map.entry("musique", 1), Map.entry("marcher_au_clic", 1), Map.entry("costume", 1), Map.entry("particules", 2), Map.entry("meteo", 1),
            Map.entry("ecran3d", 1), Map.entry("doom", 1), Map.entry("fresque", 2), Map.entry("peindre", 4), Map.entry("fresque_effacer", 1),
            Map.entry("obscurite", 1), Map.entry("lumiere", 2));

    private final Program prog;
    private final Set<String> roomTags;
    private final List<Diag> out = new ArrayList<>();
    private final Set<String> defined = new HashSet<>(SPECIALS);
    private final Set<String> reported = new HashSet<>();

    /** Les images et sons de la bibliothèque (« img:nom », « son:nom ») ; null : on ne vérifie pas. */
    private Set<String> media;
    /** Le propriétaire peut-il utiliser des images et sons par adresse (https://…) ? null : on ne vérifie pas. */
    private Boolean urlsAllowed;

    private Checker(Program prog, Set<String> roomTags) {
        this.prog = prog;
        this.roomTags = roomTags;
    }

    /** roomTags : les tags de la room (null : on ne vérifie pas les tags). */
    static List<Diag> check(Program prog, Set<String> roomTags) {
        return check(prog, roomTags, null, null);
    }

    static List<Diag> check(Program prog, Set<String> roomTags, Set<String> media, Boolean urlsAllowed) {
        Checker c = new Checker(prog, roomTags);
        c.media = media;
        c.urlsAllowed = urlsAllowed;
        c.run();
        return c.out;
    }

    private static final java.util.regex.Pattern MEDIA_REF = java.util.regex.Pattern.compile("(img|son):[a-z0-9_]{1,32}");

    private void mediaLiteral(String v, int line) {
        String low = v.trim().toLowerCase(java.util.Locale.ROOT);
        if (media != null && MEDIA_REF.matcher(low).matches() && !media.contains(low) && reported.add("media:" + low))
            out.add(new Diag(line, false, "« " + low + " » n'est pas dans la bibliothèque d'images et de sons (« :script media » "
                    + "pour la liste ; un staff l'ajoute avec « :script " + (low.startsWith("img") ? "image" : "son") + " "
                    + low.substring(4) + " https://… »)"));
        if (Boolean.FALSE.equals(urlsAllowed) && (low.startsWith("https://") || low.startsWith("http://"))
                && !low.contains(" ") && reported.add("url:" + low))
            out.add(new Diag(line, false, "si c'est une image ou un son : les adresses https:// sont réservées aux rangs qui ont "
                    + "la permission " + Policy.MEDIA_PERMISSION + " ; utilise la bibliothèque (« img:nom », « son:nom »)"));
    }

    private void run() {
        // 1. tout ce qui est défini quelque part
        for (Func f : prog.funcs().values()) {
            defined.addAll(f.params());
            collectDefs(f.body());
            if (Parser.COMMANDS.contains(f.name().toLowerCase()))
                out.add(new Diag(f.line(), true, "la fonction « " + f.name() + " » porte le nom d'une commande du langage : "
                        + "« " + f.name() + "(…) » lancerait la commande, jamais ta fonction. Renomme-la."));
            else if (Builtins.NAMES.contains(f.name().toLowerCase()))
                out.add(new Diag(f.line(), false, "la fonction « " + f.name() + " » remplace la fonction intégrée du même nom "
                        + "dans ce script (c'est voulu ?)"));
        }
        collectDefs(prog.init());
        for (Handler h : prog.handlers()) collectDefs(h.body());
        for (Test t : prog.tests()) collectDefs(t.body());

        // 2. les vérifications
        for (Stmt s : prog.init()) stmt(s, null);
        for (Handler h : prog.handlers()) {
            if (h.arg() != null) expr(h.arg(), h.kind());
            for (Stmt s : h.body()) stmt(s, h.kind());
        }
        for (Func f : prog.funcs().values()) for (Stmt s : f.body()) stmt(s, null);
        for (Test t : prog.tests()) for (Stmt s : t.body()) stmt(s, null);
        out.sort((a, b) -> Integer.compare(a.line(), b.line()));
    }

    private void collectDefs(List<Stmt> body) {
        for (Stmt s : body) {
            switch (s) {
                case Assign a -> {
                    if (a.target() instanceof Var v) defined.add(v.name());
                }
                case Local l -> defined.add(l.name());
                case If i -> {
                    for (List<Stmt> b : i.bodies()) collectDefs(b);
                    collectDefs(i.otherwise());
                }
                case While w -> collectDefs(w.body());
                case ForEach f -> {
                    defined.add(f.var());
                    collectDefs(f.body());
                }
                case ForRange f -> {
                    defined.add(f.var());
                    collectDefs(f.body());
                }
                case Repeat r -> collectDefs(r.body());
                default -> {}
            }
        }
    }

    private void stmt(Stmt s, Kind ctx) {
        switch (s) {
            case Assign a -> {
                if (a.target() instanceof Get g && RESERVEES.contains(g.name()))
                    out.add(new Diag(a.line(), !(g.name().equals("x") || g.name().equals("y") || g.name().equals("nom")),
                            "si c'est un joueur, un bot ou un sprite : « ." + g.name() + " » est une propriété intégrée, elle ne se "
                            + "change pas. Utilise un autre nom (par ex. « ." + g.name() + "_jeu »). Pour un dictionnaire, c'est permis."));
                if (!(a.target() instanceof Var)) expr(a.target(), ctx);
                expr(a.value(), ctx);
            }
            case Local l -> expr(l.value(), ctx);
            case If i -> {
                for (Expr c : i.conds()) expr(c, ctx);
                for (List<Stmt> b : i.bodies()) for (Stmt x : b) stmt(x, ctx);
                for (Stmt x : i.otherwise()) stmt(x, ctx);
            }
            case While w -> {
                expr(w.cond(), ctx);
                for (Stmt x : w.body()) stmt(x, ctx);
            }
            case ForEach f -> {
                expr(f.iter(), ctx);
                for (Stmt x : f.body()) stmt(x, ctx);
            }
            case ForRange f -> {
                expr(f.from(), ctx);
                expr(f.to(), ctx);
                if (f.step() != null) expr(f.step(), ctx);
                for (Stmt x : f.body()) stmt(x, ctx);
            }
            case Repeat r -> {
                expr(r.count(), ctx);
                for (Stmt x : r.body()) stmt(x, ctx);
            }
            case Wait w -> expr(w.amount(), ctx);
            case Return r -> {
                if (r.value() != null) expr(r.value(), ctx);
            }
            case Cmd c -> {
                Integer min = MIN_ARGS.get(c.name());
                if (min != null && c.args().size() < min)
                    out.add(new Diag(c.line(), true, "« " + c.name() + " » attend au moins " + min + " valeur(s)"));
                for (Expr e : c.args()) expr(e, ctx);
            }
            case ExprStmt e -> expr(e.e(), ctx);
            default -> {}
        }
    }

    private void expr(Expr e, Kind ctx) {
        switch (e) {
            case Var v -> {
                String n = v.name();
                if (!defined.contains(n)) {
                    if (reported.add("var:" + n))
                        out.add(new Diag(v.line(), false, "« " + n + " » n'est définie nulle part (elle vaudra rien)"
                                + suggest(n, defined)));
                } else {
                    eventVar(n, v.line(), ctx);
                }
            }
            case TagRef t -> {
                if (roomTags != null && !roomTags.contains(t.name()) && reported.add("tag:" + t.name()))
                    out.add(new Diag(t.line(), false, "le tag #" + t.name() + " n'existe pas dans cette room (« :tag "
                            + t.name() + " » puis double-clic sur les furnis)" + suggest(t.name(), roomTags)));
            }
            case Call c -> {
                Func f = prog.funcs().get(c.name());
                if (f != null) {
                    if (f.params().size() != c.args().size())
                        out.add(new Diag(c.line(), true, c.name() + " attend " + f.params().size() + " valeur(s), "
                                + c.args().size() + " données"));
                } else if (!Builtins.NAMES.contains(c.name().toLowerCase())) {
                    Set<String> all = new HashSet<>(Builtins.NAMES);
                    all.addAll(prog.funcs().keySet());
                    out.add(new Diag(c.line(), true, "fonction inconnue « " + c.name() + " »" + suggest(c.name(), all)));
                }
                for (Expr a : c.args()) expr(a, ctx);
            }
            case Interp in -> {
                for (Expr p : in.parts()) expr(p, ctx);
            }
            case Str st -> mediaLiteral(st.v(), st.line());
            case ListLit l -> {
                for (Expr x : l.items()) expr(x, ctx);
            }
            case DictLit d -> {
                for (Expr x : d.values()) expr(x, ctx);
            }
            case Bin b -> {
                expr(b.a(), ctx);
                expr(b.b(), ctx);
            }
            case Un u -> expr(u.a(), ctx);
            case Get g -> expr(g.obj(), ctx);
            case Index i -> {
                expr(i.obj(), ctx);
                expr(i.idx(), ctx);
            }
            default -> {}
        }
    }

    /** Une variable d'événement (touche, choix, message…) lue dans un gestionnaire qui ne la fournit pas. */
    private void eventVar(String n, int line, Kind ctx) {
        if (ctx == null) return;
        Kind need = switch (n) {
            case "touche" -> Kind.TOUCHE;
            case "choix", "choix_texte", "menu_id" -> Kind.CHOISIT;
            case "message" -> Kind.DIT;
            case "cible" -> Kind.CLIQUE;
            case "pixel_x", "pixel_y", "pixel_couleur" -> Kind.PEINT;
            default -> null;
        };
        if (n.equals("furni") && ctx != Kind.MARCHE && ctx != Kind.QUITTE && ctx != Kind.CLIQUE && !defined.contains("furni#"))
            out.add(new Diag(line, false, "« furni » n'existe que dans quand marche sur / quitte / clique"));
        if (n.equals("moi") && (ctx == Kind.TIMER || ctx == Kind.DEMARRAGE))
            out.add(new Diag(line, false, "pas de « moi » dans « toutes les … » ni « au demarrage » (aucun joueur "
                    + "n'a déclenché le bloc) : utilise « pour chaque j dans joueurs »"));
        if (need == Kind.CLIQUE && (ctx == Kind.CLIQUE_CASE || ctx == Kind.PEINT)) need = null;
        if (need != null && need != ctx)
            out.add(new Diag(line, false, "« " + n + " » n'existe que dans « quand " + need.name().toLowerCase() + " »"));
    }

    static String suggest(String name, Set<String> candidates) {
        String best = null;
        int bestD = 3;
        for (String c : candidates) {
            int d = lev(name.toLowerCase(), c.toLowerCase());
            if (d < bestD && !c.equals(name)) {
                bestD = d;
                best = c;
            }
        }
        return best == null ? "" : " — voulais-tu dire « " + best + " » ?";
    }

    private static int lev(String a, String b) {
        if (Math.abs(a.length() - b.length()) > 3) return 99;
        int[] prev = new int[b.length() + 1], cur = new int[b.length() + 1];
        for (int j = 0; j <= b.length(); j++) prev[j] = j;
        for (int i = 1; i <= a.length(); i++) {
            cur[0] = i;
            for (int j = 1; j <= b.length(); j++) {
                int cost = a.charAt(i - 1) == b.charAt(j - 1) ? 0 : 1;
                cur[j] = Math.min(Math.min(cur[j - 1] + 1, prev[j] + 1), prev[j - 1] + cost);
            }
            int[] t = prev;
            prev = cur;
            cur = t;
        }
        return prev[b.length()];
    }

    static Map<String, Integer> unused() {
        return new HashMap<>();
    }
}
