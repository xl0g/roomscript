package roomscript;

/** L'arbitre 3D sans room : murs, ligne de vue, visée. */
public class Monde3DTest {
    static int ok, ko;

    static void check(boolean c, String w) {
        if (c) ok++;
        else {
            ko++;
            System.out.println("ÉCHEC : " + w);
        }
    }

    public static void main(String[] a) {
        Monde3D m = new Monde3D(null);
        String[] rows = {"#######", "#.....#", "#..#..#", "#.....#", "#######"};
        m.cases = new char[rows.length][];
        for (int i = 0; i < rows.length; i++) m.cases[i] = rows[i].toCharArray();
        check(m.libre(1.5, 1.5) && !m.libre(3.5, 2.5) && !m.libre(-1, 0), "cases libres et murs");
        check(m.ligneDeVue(1.5, 1.5, 5.5, 1.5), "ligne de vue dégagée");
        check(!m.ligneDeVue(1.5, 2.5, 5.5, 2.5), "le pilier cache la cible");
        double[] joueur = {1.5, 1.5, 0, 0};                 // regarde vers +x
        check(m.vise(joueur, 5.5, 1.5, 0.35) > 3.9, "cible droit devant : touchée");
        check(m.vise(joueur, 5.5, 3.5, 0.35) < 0, "cible à côté : ratée");
        double[] derriere = {1.5, 2.5, 0, 0};
        check(m.vise(derriere, 5.5, 2.5, 0.35) < 0, "derrière le pilier : ratée");
        double[] demi = {5.5, 1.5, Math.PI, 0};             // regarde vers -x
        check(m.vise(demi, 1.5, 1.5, 0.35) > 3.9, "dans l'autre sens");
        System.out.println("Monde3DTest : " + ok + " OK, " + ko + " échec(s)");
        if (ko > 0) System.exit(1);
    }
}
