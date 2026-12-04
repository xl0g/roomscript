package roomscript;

/** Store sur la vraie base (RS_DB_URL, RS_DB_USER, RS_DB_PASS) : rooms fictives 990001 et 990002, effacées à la fin. */
public class StoreTest {
    static int ok, ko;

    static void check(boolean c, String what) {
        if (c) ok++;
        else {
            ko++;
            System.out.println("ÉCHEC : " + what);
        }
    }

    static String err(Runnable r) {
        try {
            r.run();
            return null;
        } catch (ScriptError e) {
            return e.getMessage();
        }
    }

    public static void main(String[] args) throws Exception {
        String url = System.getenv("RS_DB_URL");
        Media.Db db = () -> java.sql.DriverManager.getConnection(url, System.getenv("RS_DB_USER"), System.getenv("RS_DB_PASS"));
        int A = 990001, B = 990002;
        Store s1 = new Store(db);
        s1.init();
        s1.wipe(A);
        s1.wipe(B);
        Values.Dict inv = new Values.Dict();
        inv.put("Épée", 1.0);
        java.util.List<Object> pot = Engine.newList();
        pot.add(1.0);
        pot.add("rouge");
        inv.put("potions", pot);
        s1.save(A, 7, "Lucas", "niveau", 4.0, 1);
        s1.save(A, 7, "Lucas", "inventaire", inv, 1);
        s1.save(A, 8, "Emma", "niveau", 9.0, 1);
        s1.save(A, 9, "Noa", "niveau", 2.0, 1);
        s1.save(A, 0, null, "record", 42.5, 1);
        s1.save(B, 7, "Lucas", "niveau", 100.0, 1);
        check(s1.load(A, 7, "niveau", 1).equals(4.0), "relu avant écriture en base");
        s1.flush(null);
        Store s2 = new Store(db); // comme après un redémarrage
        check(Double.valueOf(4.0).equals(s2.load(A, 7, "NIVEAU", 1)), "relu après redémarrage (clé sans majuscules)");
        Object back = s2.load(A, 7, "inventaire", 1);
        check(back instanceof Values.Dict d && Double.valueOf(1.0).equals(d.get("epee")) && ((java.util.List<?>) d.get("potions")).get(1).equals("rouge"),
                "dictionnaire et liste relus");
        check(Double.valueOf(42.5).equals(s2.load(A, 0, "record", 1)), "donnée de la room");
        check(Double.valueOf(100.0).equals(s2.load(B, 7, "niveau", 1)) && Double.valueOf(4.0).equals(s2.load(A, 7, "niveau", 1)),
                "chaque room a ses propres données");
        java.util.List<Object> top = s2.ranking(A, "niveau", 2, false, 1);
        check(top.size() == 2 && ((java.util.List<?>) top.get(0)).get(0).equals("Emma") && ((java.util.List<?>) top.get(1)).get(0).equals("Lucas"),
                "classement décroissant : " + top);
        java.util.List<Object> asc = s2.ranking(A, "niveau", 1, true, 1);
        check(((java.util.List<?>) asc.get(0)).get(0).equals("Noa"), "classement croissant");
        s2.save(A, 7, "Lucas", "niveau", 50.0, 1);
        java.util.List<Object> top2 = s2.ranking(A, "niveau", 1, false, 1);
        check(((java.util.List<?>) top2.get(0)).get(0).equals("Lucas"), "une sauvegarde toute fraîche compte dans le classement");
        s2.save(A, 7, "Lucas", "niveau", null, 1);
        s2.flush(null);
        check(new Store(db).load(A, 7, "niveau", 1) == null, "effacée");
        // quotas
        check(err(() -> s2.save(A, 7, "Lucas", "gros", "x".repeat(Store.MAX_VALUE + 10), 1)) != null, "valeur trop grande refusée");
        for (int i = 0; i < Store.MAX_PLAYER_KEYS - 1; i++) s2.save(A, 8, "Emma", "k" + i, (double) i, 1);
        check(err(() -> s2.save(A, 8, "Emma", "encore_une", 1.0, 1)) != null, "100 clés par joueur au plus");
        check(err(() -> s2.save(A, 8, "Emma", "k5", 6.0, 1)) == null, "remplacer une clé existante reste permis");
        check(err(() -> s2.save(A, 0, null, "drop table; --", 1.0, 1)) != null, "nom de clé bizarre refusé");
        int[] c = s2.count(A);
        check(c[0] > 100, "compte : " + c[0] + " données");
        check(s2.wipe(A) > 100 && s2.wipe(B) == 1, "tout effacé");
        check(new Store(db).load(A, 8, "k5", 1) == null, "vraiment effacé");
        System.out.println("StoreTest : " + ok + " OK, " + ko + " échec(s)");
        if (ko > 0) System.exit(1);
    }
}
