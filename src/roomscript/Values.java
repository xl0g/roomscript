package roomscript;

/** Les valeurs du langage, en plus des nombres (Double), textes, booléens, listes et rien (null). */
final class Values {
    private Values() {}

    /** Un joueur, par son id : on va chercher son avatar dans la room au moment de l'utiliser. */
    record Player(int id, String name) {}

    /** Un bot créé par le script (creer_bot), par son id. */
    record Npc(int id) {}

    /** Un furni de la room, par son id. */
    record Furni(int id) {}

    /** Une case de la room. */
    record Tile(int x, int y) {}

    /** Un élément d'interface (carte, image, bouton…) à mettre dans un panneau. */
    record Ui(String kind, java.util.List<Object> args) {}

    /** Une image dessinée par le client sur une case (sprite(…)), par son id. */
    record Sprite(int id) {}


    /**
     * Un dictionnaire : des valeurs rangées sous un nom ({pv: 10, nom: "Rex"}). Les clés gardent leur écriture mais se
     * retrouvent sans tenir compte des majuscules ni des accents (d.PV = d["pv"]). Mettre rien sous une clé l'enlève.
     */
    static final class Dict {
        static final int MAX = 10_000;
        private final java.util.LinkedHashMap<String, Object[]> m = new java.util.LinkedHashMap<>();

        private static String norm(String k) {
            return Lexer.fold(k);
        }

        synchronized Object get(String k) {
            Object[] e = m.get(norm(k));
            return e == null ? null : e[1];
        }

        synchronized boolean has(String k) {
            return m.containsKey(norm(k));
        }

        /** false si le dictionnaire est plein. */
        synchronized boolean put(String k, Object v) {
            String n = norm(k);
            if (v == null) {
                m.remove(n);
                return true;
            }
            Object[] e = m.get(n);
            if (e != null) {
                e[1] = v;
                return true;
            }
            if (m.size() >= MAX) return false;
            m.put(n, new Object[] {k, v});
            return true;
        }

        synchronized Object remove(String k) {
            Object[] e = m.remove(norm(k));
            return e == null ? null : e[1];
        }

        synchronized int size() {
            return m.size();
        }

        /** Les paires [clé, valeur], copiées (on peut modifier le dictionnaire en les parcourant). */
        synchronized java.util.List<Object[]> entries() {
            java.util.List<Object[]> out = new java.util.ArrayList<>();
            for (Object[] e : m.values()) out.add(new Object[] {e[0], e[1]});
            return out;
        }
    }

    /** Un rectangle de cases. */
    record Zone(int x1, int y1, int x2, int y2) {
        /** une room fait au plus 256 cases de côté : une zone plus grande est ramenée à la room (pas de boucle géante) */
        Zone {
            x1 = Math.max(-1, Math.min(256, x1));
            y1 = Math.max(-1, Math.min(256, y1));
            x2 = Math.max(-1, Math.min(256, x2));
            y2 = Math.max(-1, Math.min(256, y2));
        }

        boolean contains(int x, int y) {
            return x >= Math.min(x1, x2) && x <= Math.max(x1, x2) && y >= Math.min(y1, y2) && y <= Math.max(y1, y2);
        }
    }
}
