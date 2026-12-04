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

    /** Un rectangle de cases. */
    record Zone(int x1, int y1, int x2, int y2) {
        boolean contains(int x, int y) {
            return x >= Math.min(x1, x2) && x <= Math.max(x1, x2) && y >= Math.min(y1, y2) && y <= Math.max(y1, y2);
        }
    }
}
