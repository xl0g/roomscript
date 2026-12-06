package roomscript;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import java.util.ArrayList;
import java.util.Collection;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;
import polaris.hotel.users.User;

/**
 * Le monde en 3D d'un script : un niveau en grille, des objets, et les joueurs qui y sont entrés.
 * Le navigateur de chaque joueur dessine la vue (raycasting) et déplace son joueur ; le serveur reste l'arbitre :
 * chaque position est vérifiée (murs, vitesse), et les tirs sont calculés ici (visée et ligne de vue).
 */
final class Monde3D {
    static final int MAX_COTE = 64;
    static final int MAX_OBJETS = 200;
    static final double VITESSE_MAX = 4.5;        // cases par seconde (le client va à 3)
    static final double RAYON = 0.2;              // l'épaisseur d'un joueur
    private static final AtomicInteger NEXT_ID = new AtomicInteger(1);

    private final Engine e;
    volatile char[][] cases;                      // [y][x] ; '.' ou ' ' : vide
    volatile JsonObject monde;                    // le message envoyé aux joueurs (sans la carte, renvoyée à part)
    /** les caractères de sol (en plus de « . » et « espace ») : on y marche (lave, eau…) */
    volatile Set<Character> sols = Set.of();

    static final class Obj {
        final int id;
        volatile JsonObject img;
        volatile String emoji;
        volatile Object imageValue;
        volatile double x, y, taille = 1, dur, hauteur;
        volatile boolean visible = true;

        Obj(int id) {
            this.id = id;
        }
    }

    final ConcurrentHashMap<Integer, Obj> objets = new ConcurrentHashMap<>();
    final ConcurrentHashMap<Integer, ConcurrentHashMap<String, Object>> vars = new ConcurrentHashMap<>();
    /** joueur → [x, y, angle, heure de la dernière position (ms)] ; seulement ceux qui sont en 3D */
    final ConcurrentHashMap<Integer, double[]> pos = new ConcurrentHashMap<>();
    private final Set<Integer> dirty = ConcurrentHashMap.newKeySet();
    private final Set<Integer> gone = ConcurrentHashMap.newKeySet();
    private final AtomicBoolean flushQueued = new AtomicBoolean();
    volatile boolean posChanged;
    /** Un écran (ecran3d) : toute la room reçoit les positions des joueurs en 3D, pour regarder la partie. */
    volatile boolean spectateurs;
    private final ConcurrentHashMap<Integer, Long> dernierTir = new ConcurrentHashMap<>();

    Monde3D(Engine e) {
        this.e = e;
    }

    // --- la carte ----------------------------------------------------------------------------------
    boolean libre(double x, double y) {
        char[][] c = cases;
        if (c == null) return false;
        int ix = (int) Math.floor(x), iy = (int) Math.floor(y);
        if (iy < 0 || iy >= c.length || ix < 0 || ix >= c[iy].length) return false;
        char ch = c[iy][ix];
        return ch == '.' || ch == ' ' || sols.contains(ch);
    }

    /** Aucune case pleine entre deux points (on avance par petits pas). */
    boolean ligneDeVue(double x1, double y1, double x2, double y2) {
        double dx = x2 - x1, dy = y2 - y1;
        double d = Math.sqrt(dx * dx + dy * dy);
        int n = (int) Math.ceil(d / 0.08);
        for (int k = 1; k < n; k++) {
            double t = (double) k / n;
            if (!libre(x1 + dx * t, y1 + dy * t)) return false;
        }
        return true;
    }

    char caseEn(int x, int y) {
        char[][] c = cases;
        if (c == null || y < 0 || y >= c.length || x < 0 || x >= c[y].length) return '#';
        return c[y][x];
    }

    // --- les messages -----------------------------------------------------------------------------
    JsonObject carteMsg() {
        JsonObject o = monde.deepCopy();
        JsonArray rows = new JsonArray();
        for (char[] r : cases) rows.add(new String(r));
        o.add("rows", rows);
        return o;
    }

    static JsonObject objJson(Obj o, boolean avecMouvement) {
        JsonObject j = new JsonObject();
        j.addProperty("i", o.id);
        j.addProperty("x", Math.round(o.x * 100) / 100.0);
        j.addProperty("y", Math.round(o.y * 100) / 100.0);
        j.addProperty("s", o.taille);
        if (o.hauteur != 0) j.addProperty("h", o.hauteur);
        if (o.img != null) j.add("img", o.img);
        else j.addProperty("e", o.emoji);
        if (!o.visible) j.addProperty("v", 0);
        if (avecMouvement && o.dur > 0) j.addProperty("d", o.dur);
        return j;
    }

    /** Tout le monde 3D pour un joueur qui arrive ou qui entre dans la vue. */
    void envoyerTout(User u) {
        if (cases == null) return;
        e.plugin().sendRaw(u, carteMsg().toString());
        JsonArray up = new JsonArray();
        for (Obj o : objets.values()) up.add(objJson(o, false));
        envoyerObjets(u, up, null, true);
    }

    private void envoyerObjets(User u, JsonArray up, JsonArray del, boolean reset) {
        List<JsonArray> parts = new ArrayList<>();
        JsonArray part = new JsonArray();
        int len = 0;
        for (var x : up) {
            int l = x.toString().length();
            if (len + l > 12_000 && part.size() > 0) {
                parts.add(part);
                part = new JsonArray();
                len = 0;
            }
            part.add(x);
            len += l + 1;
        }
        if (part.size() > 0 || parts.isEmpty()) parts.add(part);
        boolean first = true;
        for (JsonArray p : parts) {
            JsonObject m = new JsonObject();
            m.addProperty("t", "o3d");
            m.addProperty("room", e.roomId);
            if (first && reset) m.addProperty("reset", true);
            if (first && del != null && del.size() > 0) m.add("del", del);
            m.add("up", p);
            first = false;
            e.plugin().sendRaw(u, m.toString());
        }
    }

    void changed(int id) {
        dirty.add(id);
        planifier();
    }

    void supprime(int id) {
        objets.remove(id);
        vars.remove(id);
        gone.add(id);
        planifier();
    }

    private void planifier() {
        if (e.room == null) return;
        if (flushQueued.compareAndSet(false, true)) {
            e.plugin().scheduler().schedule(() -> {
                flushQueued.set(false);
                try {
                    flush();
                } catch (RuntimeException ex) {
                    e.plugin().log(e.roomId, "warn", "3D : " + ex);
                }
            }, 50, java.util.concurrent.TimeUnit.MILLISECONDS);
        }
    }

    private void flush() {
        List<Integer> d = new ArrayList<>(dirty);
        dirty.removeAll(d);
        List<Integer> g = new ArrayList<>(gone);
        gone.removeAll(g);
        JsonArray up = new JsonArray(), del = new JsonArray();
        for (int id : d) {
            Obj o = objets.get(id);
            if (o != null) up.add(objJson(o, true));
        }
        for (int id : g) del.add(id);
        if (up.size() == 0 && del.size() == 0) return;
        for (User u : e.room.getCurrentUsers().values()) envoyerObjets(u, up, del, false);
    }

    // --- les joueurs en 3D -------------------------------------------------------------------------
    /** Une position envoyée par le client : acceptée si elle est libre et pas trop loin de la précédente. */
    void position(User u, double x, double y, double a) {
        int uid = u.getUserInfo().getId();
        double[] p = pos.get(uid);
        if (p == null || cases == null) return;
        if (!Double.isFinite(x) || !Double.isFinite(y) || !Double.isFinite(a)) return;
        long now = System.currentTimeMillis();
        double dt = Math.max(0.05, Math.min(2, (now - p[3]) / 1000.0));
        double dist = Math.hypot(x - p[0], y - p[1]);
        if (!libre(x, y) || dist > VITESSE_MAX * dt + 0.4 || !ligneDeVue(p[0], p[1], x, y)) {
            // refusé : on le remet à sa dernière position connue
            corriger(u, p[0], p[1]);
            p[3] = now;
            return;
        }
        p[0] = x;
        p[1] = y;
        p[2] = a;
        p[3] = now;
        posChanged = true;
    }

    void corriger(User u, double x, double y) {
        JsonObject o = new JsonObject();
        o.addProperty("t", "v3d");
        o.addProperty("room", e.roomId);
        o.addProperty("fix", true);
        o.addProperty("x", x);
        o.addProperty("y", y);
        e.plugin().sendRaw(u, o.toString());
    }

    /** Toutes les 100 ms : chacun voit où sont les autres (avec leur look). */
    void diffuserPositions() {
        if (!posChanged || e.room == null || (pos.isEmpty() && !spectateurs)) return;
        posChanged = false;
        Map<Integer, JsonObject> tous = new java.util.LinkedHashMap<>();
        for (Map.Entry<Integer, double[]> en : pos.entrySet()) {
            User u = e.room.getUser(en.getKey());
            if (u == null) continue;
            JsonObject j = new JsonObject();
            j.addProperty("u", en.getKey());
            j.addProperty("x", Math.round(en.getValue()[0] * 100) / 100.0);
            j.addProperty("y", Math.round(en.getValue()[1] * 100) / 100.0);
            j.addProperty("a", Math.round(en.getValue()[2] * 100) / 100.0);
            String look = e.costumes.get(en.getKey());
            j.addProperty("f", look != null ? look : u.getUserInfo().getLook());
            j.addProperty("n", u.getUserInfo().getUsername());
            tous.put(en.getKey(), j);
        }
        // chacun reçoit les AUTRES joueurs (pas lui-même) ; avec un écran dans la room (ecran3d), toute la room regarde
        Collection<Integer> dest = new ArrayList<>(pos.keySet());
        if (spectateurs) for (User v : e.room.getCurrentUsers().values()) if (!dest.contains(v.getUserInfo().getId())) dest.add(v.getUserInfo().getId());
        for (int uid : dest) {
            User u = e.room.getUser(uid);
            if (u == null) continue;
            JsonArray l = new JsonArray();
            for (Map.Entry<Integer, JsonObject> en : tous.entrySet()) if (en.getKey() != uid) l.add(en.getValue());
            JsonObject o = new JsonObject();
            o.addProperty("t", "p3d");
            o.addProperty("room", e.roomId);
            o.add("l", l);
            e.plugin().sendRaw(u, o.toString());
        }
    }

    /**
     * Un tir : la cible la plus proche dans la direction du joueur, visible (pas de mur entre), objets et autres
     * joueurs ; null si rien n'est touché. Renvoie [cible, distance].
     */
    Object[] tir(User u) {
        int uid = u.getUserInfo().getId();
        double[] p = pos.get(uid);
        if (p == null) return null;
        long now = System.currentTimeMillis();
        Long last = dernierTir.get(uid);
        if (last != null && now - last < 220) return null; // 4 tirs par seconde au plus
        dernierTir.put(uid, now);
        Object best = null;
        double bestD = 99;
        for (Obj o : objets.values()) {
            if (!o.visible) continue;
            double d = vise(p, o.x, o.y, 0.35 * o.taille);
            if (d >= 0 && d < bestD) {
                bestD = d;
                best = new Values.Obj3d(o.id);
            }
        }
        for (Map.Entry<Integer, double[]> en : pos.entrySet()) {
            if (en.getKey() == uid) continue;
            double d = vise(p, en.getValue()[0], en.getValue()[1], 0.3);
            if (d >= 0 && d < bestD) {
                User other = e.room == null ? null : e.room.getUser(en.getKey());
                if (other != null) {
                    bestD = d;
                    best = Engine.player(other);
                }
            }
        }
        montrerTir(uid, p, best == null ? portee(p) : bestD, best != null);
        return new Object[] {best, best == null ? null : bestD};
    }

    /** Jusqu'où va un tir sans cible (le premier mur), 20 cases au plus. */
    double portee(double[] p) {
        double dx = Math.cos(p[2]), dy = Math.sin(p[2]);
        for (double d = 0.1; d < 20; d += 0.05) if (!libre(p[0] + dx * d, p[1] + dy * d)) return d;
        return 20;
    }

    /** Tout le monde en 3D voit le tir : un trait du tireur jusqu'à l'impact. */
    void montrerTir(int uid, double[] p, double dist, boolean touche) {
        if (e.room == null) return;
        JsonObject o = new JsonObject();
        o.addProperty("t", "t3d");
        o.addProperty("room", e.roomId);
        o.addProperty("u", uid);
        o.addProperty("x", Math.round(p[0] * 100) / 100.0);
        o.addProperty("y", Math.round(p[1] * 100) / 100.0);
        o.addProperty("ex", Math.round((p[0] + Math.cos(p[2]) * dist) * 100) / 100.0);
        o.addProperty("ey", Math.round((p[1] + Math.sin(p[2]) * dist) * 100) / 100.0);
        if (touche) o.addProperty("hit", 1);
        String s = o.toString();
        for (int id : pos.keySet()) {
            User u = e.room.getUser(id);
            if (u != null) e.plugin().sendRaw(u, s);
        }
    }

    /** La distance jusqu'à la cible si le joueur (x, y, angle) la vise et la voit ; -1 sinon. */
    double vise(double[] p, double tx, double ty, double rayon) {
        double dx = tx - p[0], dy = ty - p[1];
        double d = Math.hypot(dx, dy);
        if (d < 0.05 || d > 40) return -1;
        double diff = Math.atan2(dy, dx) - p[2];
        while (diff > Math.PI) diff -= 2 * Math.PI;
        while (diff < -Math.PI) diff += 2 * Math.PI;
        if (Math.abs(diff) > Math.atan2(rayon, d) + 0.02) return -1;
        if (!ligneDeVue(p[0], p[1], tx, ty)) return -1;
        return d;
    }

    void oublier(int uid) {
        pos.remove(uid);
        dernierTir.remove(uid);
        posChanged = true;
    }
}
