package roomscript;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.ThreadLocalRandom;
import polaris.hotel.users.User;
import polaris.hotel.users.UserItem;
import roomscript.Values.Furni;
import roomscript.Values.Player;
import roomscript.Values.Tile;
import roomscript.Values.Zone;

/** Les fonctions intégrées du langage. */
final class Builtins {
    private Builtins() {}

    static final String HELP = "hasard, melanger, prendre, longueur, texte, nombre, arrondi, plancher, abs, min, max, "
            + "ajouter, retirer, contient, commence, majuscules, minuscules, maintenant, chrono, joueurs, joueur, "
            + "case, zone, furnis, furnis_en, tag, sur, liste, inverser, trier, position, compter, creer_bot, bots, distance, defiler, sin, cos, racine, pi, poser, remplir, "
            + "carte, image, ligne, bouton, rangee, jauge, minuteur, avatar, existe_media, "
            + "cles, valeurs, copie, sauver, charger, effacer, classement, sprite, sprites, "
            + "objet3d, objets3d, distance3d, ligne_de_vue, mur3d_en";

    /** Les éléments de panneau : nom → [arguments minimum, aide]. */
    static final java.util.Map<String, String> UI_USAGE = java.util.Map.of(
            "carte", "carte(\"titre\", image [, \"description\" [, \"#couleur\"]])",
            "image", "image(\"img:nom\" ou \"https://…\" [, largeur])",
            "ligne", "ligne(\"texte\" [, taille [, \"#couleur\"]])  (taille : \"petit\", \"normal\", \"grand\", \"titre\")",
            "bouton", "bouton(\"texte\" ou carte(…) [, \"#couleur\"])",
            "rangee", "rangee([éléments])",
            "jauge", "jauge(valeur, max [, \"texte\" [, \"#couleur\"]])",
            "minuteur", "minuteur(secondes [, \"texte\"])",
            "avatar", "avatar(joueur, bot ou \"look\" [, \"légende\"])");

    /** Les noms des fonctions intégrées (pour la vérification). */
    static final java.util.Set<String> NAMES = java.util.Set.of(HELP.split(",\\s*"));

    private static void need(String name, List<Object> a, int n, int line, String usage) {
        if (a.size() < n) throw new ScriptError(line, name + " : " + usage);
    }

    static Object call(Engine eng, String name, List<Object> a, int line) {
        ThreadLocalRandom rnd = ThreadLocalRandom.current();
        switch (name) {
            case "hasard" -> {
                if (a.size() == 1 && a.get(0) instanceof List<?> l) {
                    List<Object> s = Engine.snapshot(l);
                    return s.isEmpty() ? null : s.get(rnd.nextInt(s.size()));
                }
                need(name, a, 2, line, "hasard(1, 6) ou hasard(liste)");
                long lo = (long) Engine.num(a.get(0), line), hi = (long) Engine.num(a.get(1), line);
                if (hi < lo) {
                    long t = lo;
                    lo = hi;
                    hi = t;
                }
                return (double) rnd.nextLong(lo, hi + 1);
            }
            case "melanger" -> {
                List<Object> out = copy(list(name, a, line));
                Collections.shuffle(out, rnd);
                return out;
            }
            case "inverser" -> {
                List<Object> out = copy(list(name, a, line));
                Collections.reverse(out);
                return out;
            }
            case "trier" -> {
                List<Object> out = copy(list(name, a, line));
                out.sort((x, y) -> (x instanceof Double dx && y instanceof Double dy) ? Double.compare(dx, dy)
                        : Engine.text(x).compareToIgnoreCase(Engine.text(y)));
                return out;
            }
            case "prendre" -> {
                need(name, a, 2, line, "prendre(liste, combien)");
                List<Object> src = Engine.snapshot(list(name, a, line));
                int n = (int) Math.max(0, Math.min(src.size(), Engine.num(a.get(1), line)));
                List<Object> out = Engine.newList();
                out.addAll(src.subList(0, n));
                return out;
            }
            case "liste" -> {
                List<Object> out = Engine.newList();
                if (a.size() == 1 && !(a.get(0) instanceof List)) {
                    int n = (int) Math.min(Engine.MAX_LIST, Engine.num(a.get(0), line));
                    for (int i = 1; i <= n; i++) out.add((double) i);
                } else {
                    out.addAll(a);
                }
                return out;
            }
            case "longueur", "compter" -> {
                need(name, a, 1, line, "longueur(liste ou texte)");
                Object v = a.get(0);
                if (v instanceof List<?> l) return (double) l.size();
                if (v instanceof Values.Dict d) return (double) d.size();
                if (v == null) return 0.0;
                return (double) Engine.text(v).length();
            }
            case "texte" -> {
                need(name, a, 1, line, "texte(valeur)");
                return Engine.text(a.get(0));
            }
            case "nombre" -> {
                need(name, a, 1, line, "nombre(texte)");
                try {
                    return Engine.num(a.get(0), line);
                } catch (ScriptError e) {
                    return null;
                }
            }
            case "arrondi" -> {
                need(name, a, 1, line, "arrondi(x) ou arrondi(x, décimales)");
                double x = Engine.num(a.get(0), line);
                int d = a.size() > 1 ? (int) Engine.num(a.get(1), line) : 0;
                double f = Math.pow(10, d);
                return Math.round(x * f) / f;
            }
            case "plancher" -> {
                need(name, a, 1, line, "plancher(x)");
                return Math.floor(Engine.num(a.get(0), line));
            }
            case "abs" -> {
                need(name, a, 1, line, "abs(x)");
                return Math.abs(Engine.num(a.get(0), line));
            }
            case "min", "max" -> {
                List<Object> vals = a.size() == 1 && a.get(0) instanceof List<?> l ? Engine.snapshot(l) : a;
                if (vals.isEmpty()) return null;
                double best = Engine.num(vals.get(0), line);
                for (Object o : vals) {
                    double v = Engine.num(o, line);
                    best = name.equals("min") ? Math.min(best, v) : Math.max(best, v);
                }
                return best;
            }
            case "ajouter" -> {
                need(name, a, 2, line, "ajouter(liste, valeur)");
                List<Object> l = list(name, a, line);
                if (l.size() >= Engine.MAX_LIST) throw new ScriptError(line, "liste trop longue (" + Engine.MAX_LIST + " max)");
                l.add(a.get(1));
                return l;
            }
            case "retirer" -> {
                need(name, a, 2, line, "retirer(liste, valeur) ou retirer(dictionnaire, clé)");
                if (a.get(0) instanceof Values.Dict d) {
                    d.remove(Engine.text(a.get(1)));
                    return d;
                }
                List<Object> l = list(name, a, line);
                synchronized (l) {
                    l.removeIf(o -> Engine.eq(o, a.get(1)));
                }
                return l;
            }
            case "sin", "cos", "racine" -> {
                need(name, a, 1, line, name + "(x)");
                double x = Engine.num(a.get(0), line);
                return name.equals("sin") ? Math.sin(x) : name.equals("cos") ? Math.cos(x) : Math.sqrt(Math.max(0, x));
            }
            case "pi" -> {
                return Math.PI;
            }
            case "position" -> {
                need(name, a, 2, line, "position(liste ou texte, valeur)");
                if (a.get(0) instanceof String txt) {
                    String want = Engine.text(a.get(1));
                    return want.isEmpty() ? 0.0 : (double) (txt.indexOf(want) + 1);
                }
                List<Object> s = Engine.snapshot(list(name, a, line));
                for (int i = 0; i < s.size(); i++) if (Engine.eq(s.get(i), a.get(1))) return (double) (i + 1);
                return 0.0;
            }
            case "contient" -> {
                need(name, a, 2, line, "contient(texte ou liste, valeur)");
                Object c = a.get(0), v = a.get(1);
                if (c instanceof Values.Dict d) return d.has(Engine.text(v));
                if (c instanceof List<?> l) {
                    for (Object o : Engine.snapshot(l)) if (Engine.eq(o, v)) return true;
                    return false;
                }
                return Engine.text(c).toLowerCase(Locale.ROOT).contains(Engine.text(v).toLowerCase(Locale.ROOT));
            }
            case "commence" -> {
                need(name, a, 2, line, "commence(texte, début)");
                return Engine.text(a.get(0)).toLowerCase(Locale.ROOT).startsWith(Engine.text(a.get(1)).toLowerCase(Locale.ROOT));
            }
            case "majuscules" -> {
                need(name, a, 1, line, "majuscules(texte)");
                return Engine.text(a.get(0)).toUpperCase(Locale.ROOT);
            }
            case "minuscules" -> {
                need(name, a, 1, line, "minuscules(texte)");
                return Engine.text(a.get(0)).toLowerCase(Locale.ROOT);
            }
            case "maintenant" -> {
                return System.currentTimeMillis() / 1000.0;
            }
            case "chrono" -> {
                need(name, a, 1, line, "chrono(secondes)");
                long tenths = Math.round(Engine.num(a.get(0), line) * 10);
                if (tenths < 0) tenths = 0;
                return String.format(Locale.ROOT, "%d:%02d.%d", tenths / 600, (tenths % 600) / 10, tenths % 10);
            }
            case "joueurs" -> {
                return eng.players();
            }
            case "joueur" -> {
                need(name, a, 1, line, "joueur(\"pseudo\")");
                String want = Engine.text(a.get(0));
                if (eng.room == null) return eng.testPlayer != null && eng.testPlayer.name().equalsIgnoreCase(want) ? eng.testPlayer : null;
                for (User u : eng.room.getCurrentUsers().values())
                    if (u.getUserInfo().getUsername().equalsIgnoreCase(want)) return Engine.player(u);
                return null;
            }
            case "case" -> {
                need(name, a, 2, line, "case(x, y)");
                return new Tile((int) Engine.num(a.get(0), line), (int) Engine.num(a.get(1), line));
            }
            case "zone" -> {
                need(name, a, 4, line, "zone(x1, y1, x2, y2)");
                return new Zone((int) Engine.num(a.get(0), line), (int) Engine.num(a.get(1), line),
                        (int) Engine.num(a.get(2), line), (int) Engine.num(a.get(3), line));
            }
            case "furnis" -> {
                need(name, a, 1, line, "furnis(\"nom_du_furni\") ou furnis(zone(…))");
                return furniList(eng.items(a.get(0), line));
            }
            case "furnis_en" -> {
                need(name, a, 2, line, "furnis_en(x, y)");
                return furniList(eng.items(new Tile((int) Engine.num(a.get(0), line), (int) Engine.num(a.get(1), line)), line));
            }
            case "tag" -> {
                need(name, a, 1, line, "tag(\"nom\")");
                List<Object> out = Engine.newList();
                String tg = Lexer.fold(Engine.text(a.get(0)));
                if (eng.room == null) out.addAll(eng.testTags.getOrDefault(tg, List.of()));
                else out.addAll(eng.plugin().taggedFurni(eng.room, tg));
                return out;
            }
            case "sur" -> {
                need(name, a, 2, line, "sur(joueur, cible)");
                if (!(a.get(0) instanceof Player)) throw new ScriptError(line, "sur : le premier argument doit être un joueur");
                List<Object> one = new ArrayList<>();
                one.add(a.get(0));
                return eng.eval(new Ast.Bin(line, "dans", new Ast.Lit(line, a.get(0)), new Ast.Lit(line, a.get(1))), new Engine.Ctx());
            }
            case "creer_bot" -> {
                need(name, a, 3, line, "creer_bot(\"nom\", \"look\", case)");
                return eng.spawnBot(Engine.text(a.get(0)), Engine.text(a.get(1)), eng.tileOf(a.get(2), line), line);
            }
            case "defiler" -> {
                List<Object> l = list(name, a, line);
                synchronized (l) {
                    return l.isEmpty() ? null : l.remove(0);
                }
            }
            case "remplir" -> {
                need(name, a, 2, line, "remplir(zone(x1, y1, x2, y2), \"nom_du_furni\" [, etat [, rotation]])");
                if (!(a.get(0) instanceof Zone z)) throw new ScriptError(line, "remplir : le premier argument doit être une zone(…)");
                String furni = Engine.text(a.get(1));
                Object st = a.size() > 2 ? a.get(2) : null;
                int rot = a.size() > 3 ? (int) Engine.num(a.get(3), line) : 0;
                List<Object> out = Engine.newList();
                // rangée par rangée, de haut en bas, de gauche à droite : l[(y - y1) * largeur + (x - x1) + 1]
                for (int y = Math.min(z.y1(), z.y2()); y <= Math.max(z.y1(), z.y2()); y++) {
                    for (int x = Math.min(z.x1(), z.x2()); x <= Math.max(z.x1(), z.x2()); x++) {
                        Furni f = eng.placeFurni(furni, new Tile(x, y), rot, line);
                        out.add(f);
                    }
                }
                if (st != null) eng.setStates(out, (int) Engine.num(st, line));
                return out;
            }
            case "poser" -> {
                need(name, a, 2, line, "poser(\"nom_du_furni\", case [, rotation])");
                int rot = a.size() > 2 ? (int) Engine.num(a.get(2), line) : 0;
                return eng.placeFurni(Engine.text(a.get(0)), eng.tileOf(a.get(1), line), rot, line);
            }
            case "bots" -> {
                return eng.botList();
            }
            case "distance" -> {
                need(name, a, 2, line, "distance(a, b)");
                Tile p = eng.tileOf(a.get(0), line), q = eng.tileOf(a.get(1), line);
                if (p == null || q == null) return null;
                return (double) Math.max(Math.abs(p.x() - q.x()), Math.abs(p.y() - q.y()));
            }
            case "carte", "image", "ligne", "bouton", "jauge", "minuteur", "avatar" -> {
                int min = name.equals("carte") || name.equals("jauge") ? 2 : 1;
                need(name, a, min, line, UI_USAGE.get(name));
                if (a.size() > 4) throw new ScriptError(line, "trop de valeurs : " + UI_USAGE.get(name));
                List<Object> args = new ArrayList<>(a);
                if (name.equals("avatar")) args.set(0, eng.lookOf(a.get(0), line));
                return new Values.Ui(name, Collections.unmodifiableList(args));
            }
            case "rangee" -> {
                List<Object> items = a.size() == 1 && a.get(0) instanceof List<?> l ? Engine.snapshot(l) : new ArrayList<>(a);
                return new Values.Ui(name, Collections.unmodifiableList(items));
            }
            case "cles", "valeurs" -> {
                need(name, a, 1, line, name + "(dictionnaire)");
                if (!(a.get(0) instanceof Values.Dict d)) throw new ScriptError(line, name + " : il faut un dictionnaire, pas " + Engine.typeName(a.get(0)));
                List<Object> out = Engine.newList();
                for (Object[] e : d.entries()) out.add(name.equals("cles") ? e[0] : e[1]);
                return out;
            }
            case "copie" -> {
                need(name, a, 1, line, "copie(liste ou dictionnaire)");
                if (a.get(0) instanceof Values.Dict d) {
                    Values.Dict out = new Values.Dict();
                    for (Object[] e : d.entries()) out.put((String) e[0], e[1]);
                    return out;
                }
                if (a.get(0) instanceof List<?> l) return copy(Engine.snapshot(l));
                return a.get(0);
            }
            case "sauver" -> {
                // sauver("clé", valeur) : pour la room ; sauver(j, "clé", valeur) : pour un joueur
                boolean pl = !a.isEmpty() && a.get(0) instanceof Player;
                need(name, a, pl ? 3 : 2, line, "sauver(\"clé\", valeur) ou sauver(joueur, \"clé\", valeur)");
                eng.save(pl ? (Player) a.get(0) : null, Engine.text(a.get(pl ? 1 : 0)), a.get(pl ? 2 : 1), line);
                return null;
            }
            case "charger" -> {
                boolean pl = !a.isEmpty() && a.get(0) instanceof Player;
                need(name, a, pl ? 2 : 1, line, "charger(\"clé\" [, défaut]) ou charger(joueur, \"clé\" [, défaut])");
                Object v = eng.load(pl ? (Player) a.get(0) : null, Engine.text(a.get(pl ? 1 : 0)), line);
                Object dflt = a.size() > (pl ? 2 : 1) ? a.get(pl ? 2 : 1) : null;
                return v == null ? dflt : v;
            }
            case "effacer" -> {
                boolean pl = !a.isEmpty() && a.get(0) instanceof Player;
                need(name, a, pl ? 2 : 1, line, "effacer(\"clé\") ou effacer(joueur, \"clé\")");
                eng.save(pl ? (Player) a.get(0) : null, Engine.text(a.get(pl ? 1 : 0)), null, line);
                return null;
            }
            case "classement" -> {
                need(name, a, 1, line, "classement(\"clé\" [, combien [, \"croissant\"]])");
                int n = a.size() > 1 ? (int) Math.max(1, Math.min(50, Engine.num(a.get(1), line))) : 10;
                boolean asc = a.size() > 2 && Lexer.fold(Engine.text(a.get(2))).startsWith("croiss");
                return eng.ranking(Engine.text(a.get(0)), n, asc, line);
            }
            case "sprite" -> {
                need(name, a, 2, line, "sprite(image, case [, taille])  (image : \"img:nom\", un emoji ou https://…)");
                double size = a.size() > 2 ? Engine.num(a.get(2), line) : 1;
                return eng.spawnSprite(a.get(0), eng.tileOf(a.get(1), line), size, line);
            }
            case "sprites" -> {
                return eng.spriteList();
            }
            case "objet3d" -> {
                need(name, a, 3, line, "objet3d(image, x, y [, taille])  (image : \"img:nom\", un emoji comme \"👹\", ou https://…)");
                double size = a.size() > 3 ? Engine.num(a.get(3), line) : 1;
                return eng.creerObjet3d(a.get(0), Engine.num(a.get(1), line), Engine.num(a.get(2), line), size, line);
            }
            case "objets3d" -> {
                return eng.objets3dListe();
            }
            case "distance3d" -> {
                need(name, a, 2, line, "distance3d(a, b)  (objets 3D, joueurs en 3D, ou [x, y])");
                double[] p = eng.pos3d(a.get(0), line), q = eng.pos3d(a.get(1), line);
                if (p == null || q == null) return null;
                return Math.hypot(p[0] - q[0], p[1] - q[1]);
            }
            case "ligne_de_vue" -> {
                need(name, a, 2, line, "ligne_de_vue(a, b)  : vrai si aucun mur entre les deux");
                double[] p = eng.pos3d(a.get(0), line), q = eng.pos3d(a.get(1), line);
                if (p == null || q == null) return false;
                return eng.monde3d().ligneDeVue(p[0], p[1], q[0], q[1]);
            }
            case "mur3d_en" -> {
                need(name, a, 2, line, "mur3d_en(x, y)  : le caractère de la carte 3D (\".\" : vide)");
                return String.valueOf(eng.monde3d().caseEn((int) Math.floor(Engine.num(a.get(0), line)), (int) Math.floor(Engine.num(a.get(1), line))));
            }
            case "existe_media" -> {
                need(name, a, 1, line, "existe_media(\"img:nom\") ou existe_media(\"son:nom\")");
                return eng.mediaExists(Engine.text(a.get(0)));
            }
            default -> throw new ScriptError(line, "fonction inconnue « " + name + " » (fonctions : " + HELP + ")");
        }
    }

    private static List<Object> list(String name, List<Object> a, int line) {
        if (a.isEmpty() || !(a.get(0) instanceof List<?> l))
            throw new ScriptError(line, name + " : le premier argument doit être une liste");
        @SuppressWarnings("unchecked")
        List<Object> lo = (List<Object>) l;
        return lo;
    }

    private static List<Object> copy(List<Object> l) {
        List<Object> out = Engine.newList();
        out.addAll(Engine.snapshot(l));
        return out;
    }

    private static List<Object> furniList(List<UserItem> items) {
        List<Object> out = Engine.newList();
        for (UserItem it : items) out.add(new Furni(it.getId()));
        return out;
    }
}
