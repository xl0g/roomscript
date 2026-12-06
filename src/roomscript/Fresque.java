package roomscript;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.Statement;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ConcurrentLinkedQueue;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import polaris.Emulator;
import polaris.hotel.users.User;

/**
 * La fresque collective, allumée par un script (« fresque #toile, {largeur: 64, hauteur: 40} ») : un furni devient une
 * toile de pixels. Chacun pose un pixel, puis attend (le délai choisi par le script) avant le suivant. Les pixels sont
 * gardés en base avec qui les a posés et dans quel ordre : la toile se retrouve au prochain lancement du script, on voit
 * qui a posé chaque pixel, et la fresque se rejoue en accéléré (timelapse).
 * Ce fichier garde les toiles en base, vérifie les pixels des joueurs et parle aux clients ; c'est le script (Engine)
 * qui décide quelles toiles sont allumées.
 */
final class Fresque {
    private static final Logger LOGGER = LoggerFactory.getLogger("RoomScript");
    /** les 16 couleurs ; dans les scripts : 1 (blanc) à 16 */
    static final String[] PALETTE = {"#ffffff", "#c8c8d0", "#6b6b78", "#1a1a22", "#7a2e1c", "#e53935", "#ff8a1f", "#ffd23f",
            "#8ce04a", "#1f9d55", "#2bc6c6", "#2f7de1", "#1e2a78", "#8e44c9", "#ff7eb6", "#f2c79b"};
    static final String[] NOMS = {"blanc", "gris", "gris fonce", "noir", "brun", "rouge", "orange", "jaune", "vert clair", "vert",
            "turquoise", "bleu", "bleu nuit", "violet", "rose", "beige"};
    static final int MAX_COTE = 128, MAX_PAR_ROOM = 4, MAX_PIXELS = 200_000, DELAI_DEFAUT = 15;
    private static final int MORCEAU = 14_000;

    /** une toile : ses pixels (0-15), qui les a posés, et l'historique pour le timelapse */
    static final class F {
        final int item, w, h;
        String cle = "";            // "10:id" (au sol) ou "20:id" (au mur), pour que le client trouve le furni
        String pente = "";
        double[] marges = {0.05, 0.05, 0.05, 0.05};
        int delai = DELAI_DEFAUT;
        byte[] px;
        String[] qui;
        /** l'historique : 5 caractères par pixel (x et y en hexa sur 2, la couleur sur 1) et qui l'a posé */
        final StringBuilder log = new StringBuilder();
        final List<String> logNom = new ArrayList<>();

        F(int item, int w, int h) {
            this.item = item;
            this.w = w;
            this.h = h;
            this.px = new byte[w * h];
            this.qui = new String[w * h];
        }

        synchronized void poser(int x, int y, int c, String nom) {
            px[y * w + x] = (byte) c;
            qui[y * w + x] = nom;
            log.append(String.format("%02x%02x%x", x, y, c));
            logNom.add(nom);
        }

        /** la même toile à une autre taille (les pixels hors du nouveau cadre restent en base, pas dans cette copie) */
        synchronized F recadrer(int nw, int nh) {
            F n = new F(item, nw, nh);
            n.cle = cle;
            n.pente = pente;
            n.marges = marges;
            n.delai = delai;
            for (int i = 0; i < logNom.size(); i++) {
                int x = Integer.parseInt(log.substring(i * 5, i * 5 + 2), 16), y = Integer.parseInt(log.substring(i * 5 + 2, i * 5 + 4), 16);
                int c = Character.digit(log.charAt(i * 5 + 4), 16);
                if (x < nw && y < nh) n.poser(x, y, c, logNom.get(i));
            }
            return n;
        }

        synchronized int couleur(int x, int y) {
            return px[y * w + x];
        }

        /** retire les pixels d'un joueur (ou tous : nom null) et refait la toile avec le reste */
        synchronized int retirer(String nom) {
            StringBuilder l = new StringBuilder();
            List<String> noms = new ArrayList<>();
            int n = 0;
            for (int i = 0; i < logNom.size(); i++) {
                if (nom == null || logNom.get(i).equalsIgnoreCase(nom)) {
                    n++;
                    continue;
                }
                l.append(log, i * 5, i * 5 + 5);
                noms.add(logNom.get(i));
            }
            log.setLength(0);
            log.append(l);
            logNom.clear();
            logNom.addAll(noms);
            px = new byte[w * h];
            qui = new String[w * h];
            for (int i = 0; i < logNom.size(); i++) {
                int x = Integer.parseInt(log.substring(i * 5, i * 5 + 2), 16), y = Integer.parseInt(log.substring(i * 5 + 2, i * 5 + 4), 16);
                px[y * w + x] = (byte) Character.digit(log.charAt(i * 5 + 4), 16);
                qui[y * w + x] = logNom.get(i);
            }
            return n;
        }
    }

    private record Ecriture(int item, int x, int y, int c, int uid, String nom, long t) {}

    private final RoomScriptPlugin plugin;
    private final ConcurrentHashMap<String, Long> dernier = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<Integer, Long> dernierTimelapse = new ConcurrentHashMap<>();
    private final ConcurrentLinkedQueue<Ecriture> aEcrire = new ConcurrentLinkedQueue<>();

    Fresque(RoomScriptPlugin plugin) {
        this.plugin = plugin;
    }

    // --- base ---------------------------------------------------------------------------------------
    void init() {
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection(); Statement s = c.createStatement()) {
            s.execute("CREATE TABLE IF NOT EXISTS roomscript_fresque_px (id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY, item_id INT NOT NULL, "
                    + "x SMALLINT NOT NULL, y SMALLINT NOT NULL, c TINYINT NOT NULL, user_id INT NOT NULL, user_name VARCHAR(64) NOT NULL, "
                    + "t INT NOT NULL, KEY item (item_id, id)) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4");
        } catch (Exception e) {
            LOGGER.error("RoomScript : table des fresques", e);
        }
    }

    /** écrit les pixels en attente (toutes les 2 s, et avant un effacement) */
    synchronized void flush() {
        if (aEcrire.isEmpty()) return;
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                PreparedStatement ps = c.prepareStatement("INSERT INTO roomscript_fresque_px (item_id, x, y, c, user_id, user_name, t) "
                        + "VALUES (?, ?, ?, ?, ?, ?, ?)")) {
            Ecriture e;
            int n = 0;
            while ((e = aEcrire.poll()) != null) {
                ps.setInt(1, e.item());
                ps.setInt(2, e.x());
                ps.setInt(3, e.y());
                ps.setInt(4, e.c());
                ps.setInt(5, e.uid());
                ps.setString(6, e.nom());
                ps.setLong(7, e.t() / 1000);
                ps.addBatch();
                if (++n % 500 == 0) ps.executeBatch();
            }
            ps.executeBatch();
        } catch (Exception ex) {
            LOGGER.error("RoomScript : écriture des pixels", ex);
        }
    }

    /** la toile d'un furni, avec les pixels déjà posés (ceux qui sortent du cadre sont ignorés) */
    F charger(int item, int w, int h) {
        F f = new F(item, w, h);
        flush();
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                PreparedStatement ps = c.prepareStatement("SELECT x, y, c, user_name FROM roomscript_fresque_px WHERE item_id = ? ORDER BY id")) {
            ps.setInt(1, item);
            try (ResultSet rs = ps.executeQuery()) {
                while (rs.next()) {
                    int x = rs.getInt(1), y = rs.getInt(2), col = rs.getInt(3);
                    if (x >= 0 && y >= 0 && x < w && y < h && col >= 0 && col < 16 && f.logNom.size() < MAX_PIXELS)
                        f.poser(x, y, col, rs.getString(4));
                }
            }
        } catch (Exception e) {
            LOGGER.error("RoomScript : fresque {}", item, e);
        }
        return f;
    }

    void ecrire(F f, int x, int y, int c, int uid, String nom) {
        aEcrire.add(new Ecriture(f.item, x, y, c, uid, nom, System.currentTimeMillis()));
    }

    /** efface en base les pixels d'un joueur (ou tous : nom null) */
    void effacer(F f, String nom) {
        flush();
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                PreparedStatement ps = c.prepareStatement(nom == null ? "DELETE FROM roomscript_fresque_px WHERE item_id = ?"
                        : "DELETE FROM roomscript_fresque_px WHERE item_id = ? AND user_name = ?")) {
            ps.setInt(1, f.item);
            if (nom != null) ps.setString(2, nom);
            ps.executeUpdate();
        } catch (Exception e) {
            LOGGER.error("RoomScript : fresque {}", f.item, e);
        }
    }

    // --- messages au client -------------------------------------------------------------------------
    static JsonObject etat(int roomId, java.util.Collection<F> toiles) {
        JsonObject o = new JsonObject();
        o.addProperty("t", "fqs");
        o.addProperty("room", roomId);
        JsonArray l = new JsonArray();
        List<F> fs = new ArrayList<>(toiles);
        fs.sort((a, b) -> Integer.compare(a.item, b.item));
        for (F f : fs) {
            synchronized (f) {
                JsonObject j = new JsonObject();
                j.addProperty("k", f.cle);
                j.addProperty("id", f.item);
                j.addProperty("w", f.w);
                j.addProperty("h", f.h);
                JsonArray m = new JsonArray();
                for (double v : f.marges) m.add(v);
                j.add("m", m);
                j.addProperty("p", f.pente);
                j.addProperty("d", f.delai);
                StringBuilder sb = new StringBuilder(f.px.length);
                for (byte b : f.px) sb.append(Character.forDigit(b, 16));
                j.addProperty("px", sb.toString());
                l.add(j);
            }
        }
        o.add("l", l);
        JsonArray pal = new JsonArray();
        for (String c : PALETTE) pal.add(c);
        o.add("pal", pal);
        return o;
    }

    static JsonObject pixelMsg(int roomId, F f, int x, int y, int c) {
        JsonObject p = new JsonObject();
        p.addProperty("t", "fqp");
        p.addProperty("room", roomId);
        p.addProperty("id", f.item);
        p.addProperty("x", x);
        p.addProperty("y", y);
        p.addProperty("c", c);
        return p;
    }

    // --- les joueurs ------------------------------------------------------------------------------------
    /** un message d'un joueur sur une toile allumée ; renvoie [x, y, couleur] s'il vient de poser un pixel */
    int[] onChannel(User u, Engine e, F f, String a, JsonObject in) {
        int uid = u.getUserInfo().getId();
        switch (a) {
            case "fq" -> {
                int x = in.get("x").getAsInt(), y = in.get("y").getAsInt(), c = in.get("c").getAsInt();
                if (x < 0 || y < 0 || x >= f.w || y >= f.h || c < 0 || c >= 16) return null;
                String key = f.item + ":" + uid;
                long now = System.currentTimeMillis();
                JsonObject r = new JsonObject();
                r.addProperty("t", "fqw");
                r.addProperty("room", e.roomId);
                r.addProperty("id", f.item);
                String nom = u.getUserInfo().getUsername();
                synchronized (f) {
                    Long last = dernier.get(key);
                    long reste = last == null ? 0 : last + f.delai * 1000L - now;
                    if (reste > 0) {
                        r.addProperty("w", (int) Math.ceil(reste / 1000.0));
                        plugin.sendRaw(u, r.toString());
                        return null;
                    }
                    if (f.px[y * f.w + x] == c && f.qui[y * f.w + x] != null) return null;
                    if (f.logNom.size() >= MAX_PIXELS) {
                        plugin.tell(u, "Cette fresque est pleine (" + MAX_PIXELS + " pixels posés).");
                        return null;
                    }
                    f.poser(x, y, c, nom);
                    dernier.put(key, now);
                }
                ecrire(f, x, y, c, uid, nom);
                r.addProperty("w", f.delai);
                plugin.sendRaw(u, r.toString());
                plugin.broadcastRaw(e, pixelMsg(e.roomId, f, x, y, c));
                return new int[] {x, y, c};
            }
            case "fqi" -> {
                int x = in.get("x").getAsInt(), y = in.get("y").getAsInt();
                if (x < 0 || y < 0 || x >= f.w || y >= f.h) return null;
                JsonObject r = new JsonObject();
                r.addProperty("t", "fqi");
                r.addProperty("room", e.roomId);
                r.addProperty("id", f.item);
                r.addProperty("x", x);
                r.addProperty("y", y);
                String n;
                synchronized (f) {
                    n = f.qui[y * f.w + x];
                }
                r.addProperty("n", n == null ? "" : n);
                plugin.sendRaw(u, r.toString());
            }
            case "fqt" -> {
                Long last = dernierTimelapse.get(uid);
                if (last != null && System.currentTimeMillis() - last < 10_000) return null;
                dernierTimelapse.put(uid, System.currentTimeMillis());
                String log;
                synchronized (f) {
                    log = f.log.toString();
                }
                int n = Math.max(1, (log.length() + MORCEAU - 1) / MORCEAU);
                for (int i = 0; i < n; i++) {
                    JsonObject r = new JsonObject();
                    r.addProperty("t", "fqt");
                    r.addProperty("room", e.roomId);
                    r.addProperty("id", f.item);
                    r.addProperty("i", i);
                    r.addProperty("n", n);
                    r.addProperty("d", log.substring(Math.min(log.length(), i * MORCEAU), Math.min(log.length(), (i + 1) * MORCEAU)));
                    plugin.sendRaw(u, r.toString());
                }
            }
            default -> {
            }
        }
        return null;
    }
}
