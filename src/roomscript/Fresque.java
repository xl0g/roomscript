package roomscript;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.Statement;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ConcurrentLinkedQueue;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import polaris.Emulator;
import polaris.hotel.items.FurnitureType;
import polaris.hotel.rooms.Room;
import polaris.hotel.users.User;
import polaris.hotel.users.UserItem;

/**
 * La fresque collective : un furni de la room devient une toile de pixels. Chacun pose un pixel, puis attend
 * (le délai de la room) avant le suivant. Tout est gardé : qui a posé quoi (visible au survol) et l'ordre des pixels,
 * pour rejouer la fresque en accéléré (timelapse) et annuler ce qu'a fait un vandale.
 */
final class Fresque {
    private static final Logger LOGGER = LoggerFactory.getLogger("RoomScript");
    static final String[] PALETTE = {"#ffffff", "#c8c8d0", "#6b6b78", "#1a1a22", "#7a2e1c", "#e53935", "#ff8a1f", "#ffd23f",
            "#8ce04a", "#1f9d55", "#2bc6c6", "#2f7de1", "#1e2a78", "#8e44c9", "#ff7eb6", "#f2c79b"};
    static final int MAX_COTE = 128, MAX_PAR_ROOM = 4, MAX_PIXELS = 200_000, DELAI_DEFAUT = 15;
    private static final int MORCEAU = 14_000;

    static final class F {
        final int item, room, w, h;
        String cle;                 // "10:id" ou "20:id"
        String pente = "";
        double[] marges = {0.05, 0.05, 0.05, 0.05};
        int delai = DELAI_DEFAUT;
        byte[] px;
        String[] qui;
        /** l'historique : 5 caractères par pixel (x, y en hexa sur 2, la couleur sur 1) et le nom de qui l'a posé */
        final StringBuilder log = new StringBuilder();
        final List<String> logNom = new ArrayList<>();

        F(int item, int room, int w, int h) {
            this.item = item;
            this.room = room;
            this.w = w;
            this.h = h;
            this.px = new byte[w * h];
            this.qui = new String[w * h];
        }

        void poser(int x, int y, int c, String nom) {
            px[y * w + x] = (byte) c;
            qui[y * w + x] = nom;
            log.append(String.format("%02x%02x%x", x, y, c));
            logNom.add(nom);
        }

        void rejouer() {
            px = new byte[w * h];
            qui = new String[w * h];
            for (int i = 0; i < logNom.size(); i++) {
                int x = Integer.parseInt(log.substring(i * 5, i * 5 + 2), 16), y = Integer.parseInt(log.substring(i * 5 + 2, i * 5 + 4), 16);
                int c = Character.digit(log.charAt(i * 5 + 4), 16);
                if (x < w && y < h) {
                    px[y * w + x] = (byte) c;
                    qui[y * w + x] = logNom.get(i);
                }
            }
        }
    }

    private record Ecriture(int item, int x, int y, int c, int uid, String nom, long t) {}

    private final RoomScriptPlugin plugin;
    private final ConcurrentHashMap<Integer, F> parItem = new ConcurrentHashMap<>();
    /** les rooms dont les fresques sont chargées */
    private final ConcurrentHashMap<Integer, Boolean> chargees = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<String, Long> dernier = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<Integer, Long> dernierTimelapse = new ConcurrentHashMap<>();
    /** joueur → la taille de la fresque à créer sur le prochain furni double-cliqué */
    private final ConcurrentHashMap<Integer, int[]> choix = new ConcurrentHashMap<>();
    private final ConcurrentLinkedQueue<Ecriture> aEcrire = new ConcurrentLinkedQueue<>();

    Fresque(RoomScriptPlugin plugin) {
        this.plugin = plugin;
    }

    // --- base ---------------------------------------------------------------------------------------
    void init() {
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection(); Statement s = c.createStatement()) {
            s.execute("CREATE TABLE IF NOT EXISTS roomscript_fresques (item_id INT NOT NULL PRIMARY KEY, room_id INT NOT NULL, "
                    + "w SMALLINT NOT NULL, h SMALLINT NOT NULL, marges VARCHAR(64) NOT NULL DEFAULT '', delai INT NOT NULL DEFAULT 15, "
                    + "KEY room_id (room_id)) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4");
            s.execute("CREATE TABLE IF NOT EXISTS roomscript_fresque_px (id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY, item_id INT NOT NULL, "
                    + "x SMALLINT NOT NULL, y SMALLINT NOT NULL, c TINYINT NOT NULL, user_id INT NOT NULL, user_name VARCHAR(64) NOT NULL, "
                    + "t INT NOT NULL, KEY item (item_id, id)) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4");
        } catch (Exception e) {
            LOGGER.error("RoomScript : tables des fresques", e);
        }
    }

    /** écrit les pixels en attente (appelé toutes les 2 s, et avant un effacement) */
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

    private void charger(Room room) {
        if (chargees.putIfAbsent(room.getId(), true) != null) return;
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection()) {
            List<F> fs = new ArrayList<>();
            try (PreparedStatement ps = c.prepareStatement("SELECT item_id, w, h, marges, delai FROM roomscript_fresques WHERE room_id = ?")) {
                ps.setInt(1, room.getId());
                try (ResultSet rs = ps.executeQuery()) {
                    while (rs.next()) {
                        F f = new F(rs.getInt(1), room.getId(), rs.getInt(2), rs.getInt(3));
                        f.marges = lireMarges(rs.getString(4), f.marges);
                        f.delai = rs.getInt(5);
                        fs.add(f);
                    }
                }
            }
            for (F f : fs) {
                try (PreparedStatement ps = c.prepareStatement("SELECT x, y, c, user_name FROM roomscript_fresque_px WHERE item_id = ? ORDER BY id")) {
                    ps.setInt(1, f.item);
                    try (ResultSet rs = ps.executeQuery()) {
                        while (rs.next()) {
                            int x = rs.getInt(1), y = rs.getInt(2), col = rs.getInt(3);
                            if (x >= 0 && y >= 0 && x < f.w && y < f.h && col >= 0 && col < 16) f.poser(x, y, col, rs.getString(4));
                        }
                    }
                }
                placer(room, f);
                parItem.put(f.item, f);
            }
        } catch (Exception e) {
            chargees.remove(room.getId());
            LOGGER.error("RoomScript : fresques de la room {}", room.getId(), e);
        }
    }

    /** la clé du furni (sol 10 / mur 20) et la pente d'un furni mural, comme pour la télé de DOOM */
    private static void placer(Room room, F f) {
        UserItem it = room.getUserItem(f.item);
        f.cle = "10:" + f.item;
        f.pente = "";
        if (it != null && it.getBaseItem().getType() == FurnitureType.WALL) {
            f.cle = "20:" + f.item;
            String wp = it.getWallPosition();
            f.pente = wp != null && wp.trim().endsWith("r") ? "d" : "g";
        }
    }

    private static double[] lireMarges(String s, double[] dflt) {
        if (s == null || s.isBlank()) return dflt;
        String[] p = s.split(",");
        if (p.length != 4) return dflt;
        double[] m = new double[4];
        try {
            for (int i = 0; i < 4; i++) m[i] = Math.max(0, Math.min(0.45, Double.parseDouble(p[i].trim())));
        } catch (NumberFormatException e) {
            return dflt;
        }
        return m;
    }

    private static String marges(double[] m) {
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < 4; i++) sb.append(i > 0 ? "," : "").append(String.format(Locale.ROOT, "%.3f", m[i]));
        return sb.toString();
    }

    private void majReglages(F f) {
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                PreparedStatement ps = c.prepareStatement("UPDATE roomscript_fresques SET marges = ?, delai = ? WHERE item_id = ?")) {
            ps.setString(1, marges(f.marges));
            ps.setInt(2, f.delai);
            ps.setInt(3, f.item);
            ps.executeUpdate();
        } catch (Exception e) {
            LOGGER.error("RoomScript : réglages de la fresque {}", f.item, e);
        }
    }

    List<F> dansLaRoom(int roomId) {
        List<F> out = new ArrayList<>();
        for (F f : parItem.values()) if (f.room == roomId) out.add(f);
        out.sort((a, b) -> Integer.compare(a.item, b.item));
        return out;
    }

    void oublierRoom(int roomId) {
        flush();
        chargees.remove(roomId);
        parItem.values().removeIf(f -> f.room == roomId);
    }

    // --- messages au client -------------------------------------------------------------------------
    private JsonObject etat(Room room) {
        JsonObject o = new JsonObject();
        o.addProperty("t", "fqs");
        o.addProperty("room", room.getId());
        JsonArray l = new JsonArray();
        for (F f : dansLaRoom(room.getId())) {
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

    void onEnter(User u, Room room) {
        charger(room);
        if (!dansLaRoom(room.getId()).isEmpty()) plugin.sendRaw(u, etat(room).toString());
    }

    private void envoyerTous(Room room) {
        String msg = etat(room).toString();
        for (User v : room.getCurrentUsers().values()) plugin.sendRaw(v, msg);
    }

    // --- les joueurs ------------------------------------------------------------------------------------
    void onChannel(User u, Room room, String a, JsonObject in) {
        int id = in.has("id") ? in.get("id").getAsInt() : 0;
        F f = parItem.get(id);
        if (f == null || f.room != room.getId()) return;
        int uid = u.getUserInfo().getId();
        switch (a) {
            case "fq" -> {
                int x = in.get("x").getAsInt(), y = in.get("y").getAsInt(), c = in.get("c").getAsInt();
                if (x < 0 || y < 0 || x >= f.w || y >= f.h || c < 0 || c >= 16) return;
                String key = f.item + ":" + uid;
                long now = System.currentTimeMillis();
                JsonObject r = new JsonObject();
                r.addProperty("t", "fqw");
                r.addProperty("room", room.getId());
                r.addProperty("id", f.item);
                synchronized (f) {
                    Long last = dernier.get(key);
                    long reste = last == null ? 0 : last + f.delai * 1000L - now;
                    if (reste > 0) {
                        r.addProperty("w", (int) Math.ceil(reste / 1000.0));
                        plugin.sendRaw(u, r.toString());
                        return;
                    }
                    if (f.px[y * f.w + x] == c && f.qui[y * f.w + x] != null) return;
                    if (f.logNom.size() >= MAX_PIXELS) {
                        plugin.tell(u, "Cette fresque est pleine (" + MAX_PIXELS + " pixels posés) : le propriétaire peut l'effacer.");
                        return;
                    }
                    String nom = u.getUserInfo().getUsername();
                    f.poser(x, y, c, nom);
                    dernier.put(key, now);
                    aEcrire.add(new Ecriture(f.item, x, y, c, uid, nom, now));
                }
                r.addProperty("w", f.delai);
                plugin.sendRaw(u, r.toString());
                JsonObject p = new JsonObject();
                p.addProperty("t", "fqp");
                p.addProperty("room", room.getId());
                p.addProperty("id", f.item);
                p.addProperty("x", x);
                p.addProperty("y", y);
                p.addProperty("c", c);
                String msg = p.toString();
                for (User v : room.getCurrentUsers().values()) plugin.sendRaw(v, msg);
            }
            case "fqi" -> {
                int x = in.get("x").getAsInt(), y = in.get("y").getAsInt();
                if (x < 0 || y < 0 || x >= f.w || y >= f.h) return;
                JsonObject r = new JsonObject();
                r.addProperty("t", "fqi");
                r.addProperty("room", room.getId());
                r.addProperty("id", f.item);
                r.addProperty("x", x);
                r.addProperty("y", y);
                String n = f.qui[y * f.w + x];
                r.addProperty("n", n == null ? "" : n);
                plugin.sendRaw(u, r.toString());
            }
            case "fqt" -> {
                Long last = dernierTimelapse.get(uid);
                if (last != null && System.currentTimeMillis() - last < 10_000) return;
                dernierTimelapse.put(uid, System.currentTimeMillis());
                String log;
                synchronized (f) {
                    log = f.log.toString();
                }
                int n = Math.max(1, (log.length() + MORCEAU - 1) / MORCEAU);
                for (int i = 0; i < n; i++) {
                    JsonObject r = new JsonObject();
                    r.addProperty("t", "fqt");
                    r.addProperty("room", room.getId());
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
    }

    // --- le propriétaire : « :fresque … » ------------------------------------------------------------
    /** un double-clic sur un furni : il devient une fresque si le joueur vient de taper « :fresque creer » */
    boolean onToggle(User u, Room room, UserItem it) {
        int[] taille = choix.remove(u.getUserInfo().getId());
        if (taille == null) return false;
        charger(room);
        if (parItem.containsKey(it.getId())) {
            plugin.tell(u, "Ce furni est déjà une fresque.");
            return true;
        }
        if (dansLaRoom(room.getId()).size() >= MAX_PAR_ROOM) {
            plugin.tell(u, MAX_PAR_ROOM + " fresques par room au plus.");
            return true;
        }
        F f = new F(it.getId(), room.getId(), taille[0], taille[1]);
        placer(room, f);
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                PreparedStatement ps = c.prepareStatement("INSERT INTO roomscript_fresques (item_id, room_id, w, h, marges, delai) VALUES (?, ?, ?, ?, ?, ?)")) {
            ps.setInt(1, f.item);
            ps.setInt(2, f.room);
            ps.setInt(3, f.w);
            ps.setInt(4, f.h);
            ps.setString(5, marges(f.marges));
            ps.setInt(6, f.delai);
            ps.executeUpdate();
        } catch (Exception e) {
            LOGGER.error("RoomScript : nouvelle fresque", e);
            plugin.tell(u, "Impossible d'enregistrer la fresque pour l'instant.");
            return true;
        }
        parItem.put(f.item, f);
        plugin.tell(u, "🎨 Fresque de " + f.w + " × " + f.h + " créée ! Tout le monde peut cliquer dessus pour peindre (un pixel toutes les "
                + f.delai + " s). Réglages : « :fresque » pour l'aide.");
        envoyerTous(room);
        return true;
    }

    void commande(User u, Room room, String arg) {
        charger(room);
        String[] p = Lexer.fold(arg.toLowerCase(Locale.ROOT)).trim().split("\\s+");
        String c = p[0];
        List<F> fs = dansLaRoom(room.getId());
        switch (c) {
            case "" -> plugin.tell(u, "🎨 Fresques ici : " + fs.size() + ".  « :fresque creer 64x40 » puis double-clic sur un furni (mural ou au sol) · "
                    + "« :fresque delai 15 » (secondes entre deux pixels) · « :fresque cadre 0.12 0.08 0.12 0.08 » (marges haut droite bas gauche) · "
                    + "« :fresque annuler Pseudo » (retire ses pixels) · « :fresque effacer » · « :fresque retirer ».");
            case "creer" -> {
                int w = 64, h = 40;
                if (p.length > 1) {
                    java.util.regex.Matcher m = java.util.regex.Pattern.compile("(\\d{1,3})\\s*[x×*]\\s*(\\d{1,3})").matcher(p[1]);
                    if (!m.matches()) {
                        plugin.tell(u, "Taille : largeur x hauteur, par exemple « :fresque creer 64x40 ».");
                        return;
                    }
                    w = Integer.parseInt(m.group(1));
                    h = Integer.parseInt(m.group(2));
                }
                if (w < 4 || h < 4 || w > MAX_COTE || h > MAX_COTE) {
                    plugin.tell(u, "De 4 à " + MAX_COTE + " pixels de côté.");
                    return;
                }
                choix.put(u.getUserInfo().getId(), new int[] {w, h});
                plugin.tell(u, "Double-clique sur le furni qui servira de toile (" + w + " × " + h + " pixels).");
            }
            case "delai" -> {
                if (fs.isEmpty() || p.length < 2 || !p[1].matches("\\d{1,4}")) {
                    plugin.tell(u, fs.isEmpty() ? "Pas de fresque ici." : "« :fresque delai 15 » : les secondes entre deux pixels d'un joueur (0 à 3600).");
                    return;
                }
                int d = Math.min(3600, Integer.parseInt(p[1]));
                for (F f : fs) {
                    synchronized (f) {
                        f.delai = d;
                    }
                    majReglages(f);
                }
                plugin.tell(u, "Un pixel toutes les " + d + " s.");
                envoyerTous(room);
            }
            case "cadre" -> {
                double[] m = p.length == 5 ? lireMarges(p[1] + "," + p[2] + "," + p[3] + "," + p[4], null) : null;
                if (fs.isEmpty() || m == null) {
                    plugin.tell(u, fs.isEmpty() ? "Pas de fresque ici." : "« :fresque cadre 0.12 0.08 0.12 0.08 » : les marges haut, droite, bas, gauche (de 0 à 0.45).");
                    return;
                }
                for (F f : fs) {
                    f.marges = m;
                    majReglages(f);
                }
                plugin.tell(u, "Cadre réglé.");
                envoyerTous(room);
            }
            case "annuler" -> {
                if (p.length < 2) {
                    plugin.tell(u, "« :fresque annuler Pseudo » : retire tous les pixels qu'il a posés.");
                    return;
                }
                String cible = arg.trim().split("\\s+", 2)[1].trim();
                flush();
                int n = 0;
                for (F f : fs) {
                    synchronized (f) {
                        StringBuilder log = new StringBuilder();
                        List<String> noms = new ArrayList<>();
                        for (int i = 0; i < f.logNom.size(); i++) {
                            if (f.logNom.get(i).equalsIgnoreCase(cible)) {
                                n++;
                                continue;
                            }
                            log.append(f.log, i * 5, i * 5 + 5);
                            noms.add(f.logNom.get(i));
                        }
                        f.log.setLength(0);
                        f.log.append(log);
                        f.logNom.clear();
                        f.logNom.addAll(noms);
                        f.rejouer();
                    }
                    executer("DELETE FROM roomscript_fresque_px WHERE item_id = ? AND user_name = ?", f.item, cible);
                }
                plugin.tell(u, n + " pixel(s) de " + cible + " retiré(s).");
                envoyerTous(room);
            }
            case "effacer" -> {
                flush();
                for (F f : fs) {
                    synchronized (f) {
                        f.log.setLength(0);
                        f.logNom.clear();
                        f.rejouer();
                    }
                    executer("DELETE FROM roomscript_fresque_px WHERE item_id = ?", f.item, null);
                }
                plugin.tell(u, fs.isEmpty() ? "Pas de fresque ici." : "Fresque effacée.");
                envoyerTous(room);
            }
            case "retirer" -> {
                flush();
                for (F f : fs) {
                    parItem.remove(f.item);
                    executer("DELETE FROM roomscript_fresque_px WHERE item_id = ?", f.item, null);
                    executer("DELETE FROM roomscript_fresques WHERE item_id = ?", f.item, null);
                }
                plugin.tell(u, fs.isEmpty() ? "Pas de fresque ici." : "Fresque retirée (le furni reste).");
                envoyerTous(room);
            }
            default -> plugin.tell(u, "« :fresque » pour l'aide.");
        }
    }

    private static void executer(String sql, int item, String nom) {
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection(); PreparedStatement ps = c.prepareStatement(sql)) {
            ps.setInt(1, item);
            if (nom != null) ps.setString(2, nom);
            ps.executeUpdate();
        } catch (Exception e) {
            LOGGER.error("RoomScript : fresque {}", item, e);
        }
    }

    void onExit(int uid) {
        choix.remove(uid);
    }
}
