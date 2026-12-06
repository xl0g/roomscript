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
import java.util.concurrent.TimeUnit;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import polaris.Emulator;
import polaris.hotel.rooms.Room;
import polaris.hotel.rooms.RoomLayout;
import polaris.hotel.rooms.RoomTile;
import polaris.hotel.rooms.RoomUnit;
import polaris.hotel.rooms.RoomUserRotation;
import polaris.hotel.users.User;

/**
 * Le monde ouvert : des rooms collées les unes aux autres. Un joueur qui marche jusqu'au bord d'une room (la dernière
 * case avant le vide, du côté d'un bord relié) arrive dans la room voisine, au même endroit de son bord, et fait un pas
 * vers l'intérieur.
 * <ul>
 *   <li>les côtés : 0 = x+ (↘ à l'écran), 1 = y+ (↙), 2 = x- (↖), 3 = y- (↗) ;</li>
 *   <li>relier : au bord de la room A « :monde lien », puis au bord de la room B « :monde lien » (il faut avoir les
 *       droits dans les deux) ; les deux endroits où l'on s'est tenu se correspondent ;</li>
 *   <li>l'entrée passe par les règles normales de la room voisine (bannis, room fermée, pleine…).</li>
 * </ul>
 */
final class Monde {
    private static final Logger LOGGER = LoggerFactory.getLogger("RoomScript");
    static final int[] DX = {1, 0, -1, 0}, DY = {0, 1, 0, -1};
    static final String[] FLECHE = {"↘", "↙", "↖", "↗"};
    /** le côté → l'orientation de l'avatar qui regarde dehors (0 nord = y-, 2 est = x+, 4 sud = y+, 6 ouest = x-) */
    static final int[] ROT = {2, 4, 6, 0};
    static final int MAX_LIENS = 4;
    private static final long ATTENTE_MS = 5 * 60_000;

    /** un bord relié : la position le long du bord dans la room voisine = la position ici + decalage */
    record Lien(int cote, int cible, int coteCible, int decalage) {}

    private record Attente(int room, int cote, int le_long, long jusqua) {}

    private record Arrivee(int room, int x, int y, int cote, long jusqua) {}

    private final RoomScriptPlugin plugin;
    /** room → ses 4 côtés (null : pas relié) */
    private final ConcurrentHashMap<Integer, Lien[]> liens = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<Integer, Attente> attentes = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<Integer, Arrivee> arrivees = new ConcurrentHashMap<>();
    /** joueur → la dernière fois qu'il a changé de room par un bord (anti-aller-retour) */
    private final ConcurrentHashMap<Integer, Long> passages = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<Integer, String> noms = new ConcurrentHashMap<>();

    Monde(RoomScriptPlugin plugin) {
        this.plugin = plugin;
    }

    // --- base ---------------------------------------------------------------------------------------
    void init() {
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection(); Statement s = c.createStatement()) {
            s.execute("CREATE TABLE IF NOT EXISTS roomscript_monde (room_id INT NOT NULL, cote TINYINT NOT NULL, cible INT NOT NULL, "
                    + "cote_cible TINYINT NOT NULL, decalage INT NOT NULL DEFAULT 0, PRIMARY KEY (room_id, cote)) "
                    + "ENGINE=InnoDB DEFAULT CHARSET=utf8mb4");
            try (ResultSet rs = s.executeQuery("SELECT room_id, cote, cible, cote_cible, decalage FROM roomscript_monde")) {
                while (rs.next()) {
                    int cote = rs.getInt(2), cc = rs.getInt(4);
                    if (cote < 0 || cote > 3 || cc < 0 || cc > 3) continue;
                    liens.computeIfAbsent(rs.getInt(1), k -> new Lien[4])[cote] = new Lien(cote, rs.getInt(3), cc, rs.getInt(5));
                }
            }
        } catch (Exception e) {
            LOGGER.error("RoomScript : table du monde ouvert", e);
        }
    }

    private void sauver(int room, Lien l) {
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                PreparedStatement ps = c.prepareStatement("INSERT INTO roomscript_monde (room_id, cote, cible, cote_cible, decalage) "
                        + "VALUES (?, ?, ?, ?, ?) ON DUPLICATE KEY UPDATE cible = VALUES(cible), cote_cible = VALUES(cote_cible), "
                        + "decalage = VALUES(decalage)")) {
            ps.setInt(1, room);
            ps.setInt(2, l.cote());
            ps.setInt(3, l.cible());
            ps.setInt(4, l.coteCible());
            ps.setInt(5, l.decalage());
            ps.executeUpdate();
        } catch (Exception e) {
            LOGGER.error("RoomScript : lien du monde ouvert", e);
        }
    }

    private void effacer(int room, int cote) {
        Lien[] t = liens.get(room);
        if (t != null) t[cote] = null;
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                PreparedStatement ps = c.prepareStatement("DELETE FROM roomscript_monde WHERE room_id = ? AND cote = ?")) {
            ps.setInt(1, room);
            ps.setInt(2, cote);
            ps.executeUpdate();
        } catch (Exception e) {
            LOGGER.error("RoomScript : lien du monde ouvert", e);
        }
    }

    String nomRoom(int id) {
        Room r = Emulator.getGameEnvironment().getRoomManager().getRoom(id);
        if (r != null) {
            noms.put(id, r.getName());
            return r.getName();
        }
        String n = noms.get(id);
        if (n != null) return n;
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                PreparedStatement ps = c.prepareStatement("SELECT name FROM rooms WHERE id = ?")) {
            ps.setInt(1, id);
            try (ResultSet rs = ps.executeQuery()) {
                if (rs.next()) n = rs.getString(1);
            }
        } catch (Exception e) {
            LOGGER.error("RoomScript : nom de la room {}", id, e);
        }
        if (n == null) n = "room " + id;
        noms.put(id, n);
        return n;
    }

    // --- les bords ---------------------------------------------------------------------------------------
    private static boolean caseLa(RoomLayout l, int x, int y) {
        if (x < 0 || y < 0 || x >= l.getMapSizeX() || y >= l.getMapSizeY()) return false;
        return l.tileExists((short) x, (short) y) && !l.isVoidTile((short) x, (short) y);
    }

    /** (x, y) est la dernière case de sa rangée (ou colonne) du côté « cote » : au-delà, il n'y a que du vide. */
    static boolean auBord(RoomLayout l, int x, int y, int cote) {
        if (!caseLa(l, x, y)) return false;
        RoomTile door = l.getDoorTile();
        if (door != null && door.x == x && door.y == y) return false;
        for (int k = 1; ; k++) {
            int nx = x + DX[cote] * k, ny = y + DY[cote] * k;
            if (nx < 0 || ny < 0 || nx >= l.getMapSizeX() || ny >= l.getMapSizeY()) return true;
            if (caseLa(l, nx, ny)) return false;
        }
    }

    /** la position le long du bord : y pour les côtés x (0, 2), x pour les côtés y (1, 3) */
    static int leLong(int cote, int x, int y) {
        return cote % 2 == 0 ? y : x;
    }

    /** la case du bord « cote » à la position « le long » (null : cette rangée n'a pas de case) */
    static int[] caseDuBord(RoomLayout l, int cote, int pos) {
        int n = cote % 2 == 0 ? l.getMapSizeX() : l.getMapSizeY();
        boolean descend = cote < 2;         // côtés x+ / y+ : on cherche la plus grande coordonnée
        for (int i = 0; i < n; i++) {
            int k = descend ? n - 1 - i : i;
            int x = cote % 2 == 0 ? k : pos, y = cote % 2 == 0 ? pos : k;
            if (caseLa(l, x, y)) return auBord(l, x, y, cote) ? new int[] {x, y} : null;
        }
        return null;
    }

    /** toutes les cases d'un bord, dans l'ordre */
    static List<int[]> casesDuBord(RoomLayout l, int cote) {
        List<int[]> out = new ArrayList<>();
        int n = cote % 2 == 0 ? l.getMapSizeY() : l.getMapSizeX();
        for (int p = 0; p < n; p++) {
            int[] c = caseDuBord(l, cote, p);
            if (c != null) out.add(c);
        }
        return out;
    }

    /** le côté où le joueur se tient au bord (celui vers lequel il regarde s'il est dans un coin), ou -1 */
    static int coteSous(RoomLayout l, int x, int y, int rot) {
        int best = -1, bestD = 99;
        for (int c = 0; c < 4; c++) {
            if (!auBord(l, x, y, c)) continue;
            int d = Math.abs(ROT[c] - rot) % 8;
            d = Math.min(d, 8 - d);
            if (d < bestD) {
                bestD = d;
                best = c;
            }
        }
        return best;
    }

    // --- marcher jusqu'au bord ---------------------------------------------------------------------------
    void onStep(User u, Room room, int fx, int fy, int tx, int ty) {
        Lien[] t = liens.get(room.getId());
        if (t == null || room.getLayout() == null) return;
        int dx = Integer.signum(tx - fx), dy = Integer.signum(ty - fy);
        RoomUnit unit = u.getRoomUnit();
        if (unit == null || unit.isTeleporting) return;
        RoomTile goal = unit.getGoal();
        if (goal == null || goal.x != tx || goal.y != ty) return;    // il passe par là pour aller ailleurs
        for (int c = 0; c < 4; c++) {
            Lien l = t[c];
            if (l == null) continue;
            boolean versDehors = DX[c] != 0 ? dx == DX[c] : dy == DY[c];
            if (!versDehors || !auBord(room.getLayout(), tx, ty, c)) continue;
            int uid = u.getUserInfo().getId();
            Long last = passages.get(uid);
            if (last != null && System.currentTimeMillis() - last < 1500) return;
            passages.put(uid, System.currentTimeMillis());
            final int cote = c;
            plugin.scheduler().schedule(() -> passer(u, room, l, cote, tx, ty), RoomScriptPlugin.STEP_MS, TimeUnit.MILLISECONDS);
            return;
        }
    }

    private void passer(User u, Room room, Lien l, int cote, int x, int y) {
        try {
            RoomUnit unit = u.getRoomUnit();
            if (unit == null || u.getUserInfo().getCurrentRoom() != room || unit.getX() != x || unit.getY() != y) return;
            Room cible = Emulator.getGameEnvironment().getRoomManager().loadRoom(l.cible());
            if (cible == null) {
                plugin.tell(u, "La room voisine n'existe plus.");
                return;
            }
            if (cible.isPreLoaded()) cible.loadData();
            RoomLayout lay = cible.getLayout();
            if (lay == null) return;
            int pos = leLong(cote, x, y) + l.decalage();
            int[] spawn = null;
            for (int d = 0; d < 40 && spawn == null; d++) {
                for (int s : new int[] {pos - d, pos + d}) {
                    int[] c = s >= 0 ? caseDuBord(lay, l.coteCible(), s) : null;
                    if (c != null && lay.tileWalkable((short) c[0], (short) c[1])) {
                        spawn = c;
                        break;
                    }
                }
            }
            if (spawn == null) {
                plugin.tell(u, "Pas de passage par ici vers « " + cible.getName() + " ».");
                return;
            }
            int uid = u.getUserInfo().getId();
            arrivees.put(uid, new Arrivee(cible.getId(), spawn[0], spawn[1], l.coteCible(), System.currentTimeMillis() + 15_000));
            JsonObject o = new JsonObject();
            o.addProperty("t", "mondego");
            o.addProperty("nom", cible.getName());
            o.addProperty("c", cote);
            plugin.sendRaw(u, o.toString());
            final int[] sp = spawn;
            plugin.scheduler().schedule(() -> {
                try {
                    if (u.getUserInfo().getCurrentRoom() != room) return;
                    Emulator.getGameEnvironment().getRoomManager().enterRoomAt(u, cible.getId(), "", sp[0], sp[1]);
                } catch (Exception e) {
                    LOGGER.error("RoomScript : passage vers la room {}", cible.getId(), e);
                }
            }, 220, TimeUnit.MILLISECONDS);
        } catch (Exception e) {
            LOGGER.error("RoomScript : passage par un bord", e);
        }
    }

    // --- en entrant dans une room ------------------------------------------------------------------------
    void onEnter(User u, Room room) {
        int uid = u.getUserInfo().getId();
        Arrivee a = arrivees.remove(uid);
        plugin.scheduler().schedule(() -> {
            if (room.getUser(uid) == null) return;
            plugin.sendRaw(u, bordsMsg(room).toString());
            if (a == null || a.room() != room.getId() || System.currentTimeMillis() > a.jusqua()) return;
            RoomUnit unit = u.getRoomUnit();
            RoomLayout lay = room.getLayout();
            if (unit == null || lay == null || unit.getX() != a.x() || unit.getY() != a.y()) return;
            passages.put(uid, System.currentTimeMillis());
            int c = a.cote();
            unit.setRotation(RoomUserRotation.values()[(ROT[c] + 4) % 8]);
            for (int k = 2; k >= 1; k--) {
                int x = a.x() - DX[c] * k, y = a.y() - DY[c] * k;
                if (caseLa(lay, x, y) && lay.tileWalkable((short) x, (short) y)) {
                    unit.setGoalLocation(lay.getTile((short) x, (short) y));
                    break;
                }
            }
        }, 700, TimeUnit.MILLISECONDS);
    }

    void onExit(int uid) {
        attentes.remove(uid);
    }

    /** les bords reliés de la room, pour que le client y dessine les sorties et les panneaux */
    JsonObject bordsMsg(Room room) {
        JsonObject o = new JsonObject();
        o.addProperty("t", "monde");
        o.addProperty("room", room.getId());
        JsonArray arr = new JsonArray();
        Lien[] t = liens.get(room.getId());
        RoomLayout lay = room.getLayout();
        if (t != null && lay != null) {
            for (int c = 0; c < 4; c++) {
                if (t[c] == null) continue;
                List<int[]> cs = casesDuBord(lay, c);
                if (cs.isEmpty()) continue;
                JsonObject b = new JsonObject();
                b.addProperty("c", c);
                b.addProperty("nom", nomRoom(t[c].cible()));
                JsonArray tiles = new JsonArray();
                for (int[] p : cs) {
                    JsonArray q = new JsonArray();
                    q.add(p[0]);
                    q.add(p[1]);
                    q.add(lay.getHeightAtSquare(p[0], p[1]));
                    tiles.add(q);
                }
                b.add("cases", tiles);
                arr.add(b);
            }
        }
        o.add("l", arr);
        return o;
    }

    private void rafraichir(int roomId) {
        Room r = Emulator.getGameEnvironment().getRoomManager().getRoom(roomId);
        if (r == null || !r.isLoaded()) return;
        String msg = bordsMsg(r).toString();
        for (User v : r.getCurrentUsers().values()) plugin.sendRaw(v, msg);
    }

    // --- « :monde » ---------------------------------------------------------------------------------------
    void commande(User u, Room room, String arg) {
        String a = Lexer.fold(arg.toLowerCase()).trim();
        int uid = u.getUserInfo().getId();
        RoomUnit unit = u.getRoomUnit();
        RoomLayout lay = room.getLayout();
        if (a.isEmpty()) {
            StringBuilder sb = new StringBuilder("🌍 Monde ouvert. ");
            Lien[] t = liens.get(room.getId());
            boolean un = false;
            for (int c = 0; c < 4; c++) {
                if (t == null || t[c] == null) continue;
                sb.append(un ? " · " : "Bords reliés : ").append(FLECHE[c]).append(" ").append(nomRoom(t[c].cible()));
                un = true;
            }
            if (!un) sb.append("Aucun bord relié.");
            sb.append("  —  Relier : mets-toi tout au bord, tape « :monde lien », puis pareil au bord de la room voisine. "
                    + "« :monde retirer » (au bord) ou « :monde retirer tout ».");
            plugin.tell(u, sb.toString());
            return;
        }
        if (unit == null || lay == null) return;
        if (a.equals("retirer tout")) {
            Lien[] t = liens.get(room.getId());
            int n = 0;
            if (t != null) for (int c = 0; c < 4; c++) if (t[c] != null) {
                delier(room.getId(), c);
                n++;
            }
            plugin.tell(u, n == 0 ? "Aucun bord relié ici." : n + " bord(s) détaché(s).");
            rafraichir(room.getId());
            return;
        }
        int cote = coteSous(lay, unit.getX(), unit.getY(), unit.getBodyRotation().getValue());
        if (a.equals("retirer")) {
            Lien[] t = liens.get(room.getId());
            if (cote < 0 || t == null || t[cote] == null) {
                plugin.tell(u, "Mets-toi sur un bord relié (la dernière case avant le vide) pour le détacher, ou « :monde retirer tout ».");
                return;
            }
            delier(room.getId(), cote);
            plugin.tell(u, "Bord " + FLECHE[cote] + " détaché.");
            rafraichir(room.getId());
            return;
        }
        if (!a.equals("lien") && !a.equals("relier")) {
            plugin.tell(u, "« :monde » (l'aide), « :monde lien », « :monde retirer », « :monde retirer tout ».");
            return;
        }
        if (cote < 0) {
            plugin.tell(u, "Mets-toi tout au bord de la room : la dernière case avant le vide, du côté où l'on passera (pas la porte).");
            return;
        }
        int pos = leLong(cote, unit.getX(), unit.getY());
        Attente at = attentes.get(uid);
        if (at == null || System.currentTimeMillis() > at.jusqua() || (at.room() == room.getId() && at.cote() == cote)) {
            attentes.put(uid, new Attente(room.getId(), cote, pos, System.currentTimeMillis() + ATTENTE_MS));
            plugin.tell(u, "Bord " + FLECHE[cote] + " noté. Va dans la room voisine, mets-toi au bord, à l'endroit où l'on doit arriver, "
                    + "et tape « :monde lien » (tu as 5 minutes).");
            return;
        }
        attentes.remove(uid);
        int r1 = at.room(), c1 = at.cote(), r2 = room.getId(), c2 = cote;
        if (liens.getOrDefault(r1, new Lien[4])[c1] != null) delier(r1, c1);
        if (liens.getOrDefault(r2, new Lien[4])[c2] != null) delier(r2, c2);
        Lien l1 = new Lien(c1, r2, c2, pos - at.le_long()), l2 = new Lien(c2, r1, c1, at.le_long() - pos);
        liens.computeIfAbsent(r1, k -> new Lien[4])[c1] = l1;
        liens.computeIfAbsent(r2, k -> new Lien[4])[c2] = l2;
        sauver(r1, l1);
        sauver(r2, l2);
        plugin.tell(u, "🌍 Relié : « " + nomRoom(r1) + " » " + FLECHE[c1] + "  ⇄  " + FLECHE[c2] + " « " + nomRoom(r2) + " ». "
                + "Marche jusqu'au bord pour passer de l'une à l'autre.");
        rafraichir(r1);
        rafraichir(r2);
    }

    /** détache un bord et, de l'autre côté, le bord qui revenait ici */
    private void delier(int room, int cote) {
        Lien[] t = liens.get(room);
        Lien l = t == null ? null : t[cote];
        effacer(room, cote);
        if (l == null) return;
        Lien[] o = liens.get(l.cible());
        if (o != null && o[l.coteCible()] != null && o[l.coteCible()].cible() == room && o[l.coteCible()].coteCible() == cote) {
            effacer(l.cible(), l.coteCible());
            rafraichir(l.cible());
        }
    }
}
