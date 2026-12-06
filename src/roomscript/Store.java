package roomscript;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonNull;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import com.google.gson.JsonPrimitive;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.Statement;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.regex.Pattern;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import roomscript.Values.Dict;

/**
 * Ce que les scripts gardent d'une fois sur l'autre (sauver / charger / classement), en base.
 * <ul>
 *   <li>tout appartient à une room : un script ne lit et n'écrit que les données de SA room ;</li>
 *   <li>par joueur (sauver(j, "clé", v)) ou pour la room (sauver("clé", v)) ;</li>
 *   <li>seulement des nombres, textes, vrai/faux, listes et dictionnaires (16 000 caractères par valeur) ;</li>
 *   <li>100 clés par joueur et 300 pour la room ; 20 000 lignes par room au plus ;</li>
 *   <li>lu une fois puis gardé en mémoire ; écrit en différé (toutes les 2 s, et à l'arrêt du script).</li>
 * </ul>
 * Sans base (db null) tout reste en mémoire : c'est le cas des tests, qui ne touchent jamais aux vraies données.
 */
final class Store {
    private static final Logger LOGGER = LoggerFactory.getLogger("RoomScript");
    static final Pattern KEY = Pattern.compile("[a-z0-9_]{1,40}");
    static final int MAX_VALUE = 16_000;
    static final int MAX_PLAYER_KEYS = 100;
    static final int MAX_ROOM_KEYS = 300;
    static final int MAX_ROWS_PER_ROOM = 20_000;
    static final int MAX_DEPTH = 20;

    private final Media.Db db;

    /** room → joueur (0 : la room) → clé → JSON */
    private final ConcurrentHashMap<Integer, ConcurrentHashMap<Integer, Map<String, String>>> cache = new ConcurrentHashMap<>();
    /** écritures en attente : "room:joueur:clé" → [room, joueur, clé, json ou null, nom du joueur] */
    private final ConcurrentHashMap<String, Object[]> pending = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<Integer, Integer> rowCount = new ConcurrentHashMap<>();
    /** les caractères gardés par room (toutes valeurs confondues) : 8 millions au plus */
    private final ConcurrentHashMap<Integer, Long> roomChars = new ConcurrentHashMap<>();
    static final long MAX_CHARS_PER_ROOM = 8_000_000L;
    /** classement(…) relu au plus toutes les 2 s : « room:clé:n:sens » → [instant, résultat] */
    private final ConcurrentHashMap<String, Object[]> rankCache = new ConcurrentHashMap<>();

    Store(Media.Db db) {
        this.db = db;
    }

    void init() {
        if (db == null) return;
        try (Connection c = db.get(); Statement s = c.createStatement()) {
            s.execute("CREATE TABLE IF NOT EXISTS roomscript_data (room_id INT NOT NULL, player_id INT NOT NULL, k VARCHAR(40) NOT NULL, "
                    + "v MEDIUMTEXT NOT NULL, num DOUBLE NULL, pname VARCHAR(64) NOT NULL DEFAULT '', updated_at INT NOT NULL DEFAULT 0, "
                    + "PRIMARY KEY (room_id, player_id, k), KEY rang (room_id, k, num)) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4");
        } catch (Exception e) {
            LOGGER.error("RoomScript : table des données", e);
        }
    }

    // --- valeurs ↔ JSON -------------------------------------------------------------------------
    static JsonElement toJson(Object v, int depth, int line) {
        if (depth > MAX_DEPTH) throw new ScriptError(line, "sauver : valeur trop imbriquée");
        return switch (v) {
            case null -> JsonNull.INSTANCE;
            case Double d -> {
                if (d.isNaN() || d.isInfinite()) throw new ScriptError(line, "sauver : nombre invalide");
                yield new JsonPrimitive(d);
            }
            case String s -> new JsonPrimitive(s);
            case Boolean b -> new JsonPrimitive(b);
            case List<?> l -> {
                JsonArray a = new JsonArray();
                for (Object o : Engine.snapshot(l)) a.add(toJson(o, depth + 1, line));
                yield a;
            }
            case Dict d -> {
                JsonObject o = new JsonObject();
                for (Object[] e : d.entries()) o.add((String) e[0], toJson(e[1], depth + 1, line));
                yield o;
            }
            default -> throw new ScriptError(line, "sauver : on ne garde que des nombres, textes, vrai/faux, listes et dictionnaires, pas "
                    + Engine.typeName(v) + " (pour un joueur, garde son nom : j.nom)");
        };
    }

    static Object fromJson(JsonElement e) {
        if (e == null || e.isJsonNull()) return null;
        if (e.isJsonPrimitive()) {
            JsonPrimitive p = e.getAsJsonPrimitive();
            if (p.isBoolean()) return p.getAsBoolean();
            if (p.isNumber()) return p.getAsDouble();
            return p.getAsString();
        }
        if (e.isJsonArray()) {
            List<Object> out = Engine.newList();
            for (JsonElement x : e.getAsJsonArray()) out.add(fromJson(x));
            return out;
        }
        Dict d = new Dict();
        for (Map.Entry<String, JsonElement> en : e.getAsJsonObject().entrySet()) d.put(en.getKey(), fromJson(en.getValue()));
        return d;
    }

    static String key(String k, int line) {
        String n = Lexer.fold(k.trim());
        if (!KEY.matcher(n).matches())
            throw new ScriptError(line, "nom de donnée « " + k + " » invalide (lettres, chiffres et _, 40 au plus)");
        return n;
    }

    // --- lecture / écriture ------------------------------------------------------------------------
    private Map<String, String> bucket(int room, int player) {
        ConcurrentHashMap<Integer, Map<String, String>> r = cache.computeIfAbsent(room, k -> new ConcurrentHashMap<>());
        Map<String, String> b = r.get(player);
        if (b != null) return b;
        Map<String, String> loaded = new ConcurrentHashMap<>();
        if (db != null) {
            try (Connection c = db.get();
                    PreparedStatement ps = c.prepareStatement("SELECT k, v FROM roomscript_data WHERE room_id = ? AND player_id = ?")) {
                ps.setInt(1, room);
                ps.setInt(2, player);
                try (ResultSet rs = ps.executeQuery()) {
                    while (rs.next()) loaded.put(rs.getString(1), rs.getString(2));
                }
            } catch (Exception e) {
                LOGGER.error("RoomScript : lecture des données de la room {}", room, e);
                throw new ScriptError(0, "les données sont indisponibles pour l'instant");
            }
        }
        // les écritures pas encore en base passent devant ce qu'on vient de lire
        String prefix = room + ":" + player + ":";
        for (Map.Entry<String, Object[]> p : pending.entrySet()) {
            if (!p.getKey().startsWith(prefix)) continue;
            String k = (String) p.getValue()[2];
            if (p.getValue()[3] == null) loaded.remove(k);
            else loaded.put(k, (String) p.getValue()[3]);
        }
        Map<String, String> prev = r.putIfAbsent(player, loaded);
        return prev != null ? prev : loaded;
    }

    Object load(int room, int player, String k, int line) {
        String json = bucket(room, player).get(key(k, line));
        if (json == null) return null;
        try {
            return fromJson(JsonParser.parseString(json));
        } catch (Exception e) {
            return null;
        }
    }

    void save(int room, int player, String playerName, String k, Object v, int line) {
        String n = key(k, line);
        Map<String, String> b = bucket(room, player);
        if (db != null) rows(room); // le compte de la room est lu avant d'être modifié
        String json = null;
        if (v != null) {
            json = toJson(v, 0, line).toString();
            if (json.length() > MAX_VALUE)
                throw new ScriptError(line, "sauver : valeur trop grande (" + json.length() + " caractères, " + MAX_VALUE + " au plus)");
            int max = player == 0 ? MAX_ROOM_KEYS : MAX_PLAYER_KEYS;
            if (!b.containsKey(n) && b.size() >= max)
                throw new ScriptError(line, "sauver : trop de données " + (player == 0 ? "pour la room" : "pour ce joueur") + " (" + max + " clés au plus)");
            if (!b.containsKey(n) && db != null && rows(room) >= MAX_ROWS_PER_ROOM)
                throw new ScriptError(line, "sauver : la room a déjà " + MAX_ROWS_PER_ROOM + " données (« :script donnees effacer » pour tout effacer)");
            if (db != null) {
                String old = b.get(n);
                long delta = json.length() - (old == null ? 0 : old.length());
                if (delta > 0 && chars(room) + delta > MAX_CHARS_PER_ROOM)
                    throw new ScriptError(line, "sauver : la room garde déjà trop de données (" + MAX_CHARS_PER_ROOM / 1_000_000
                            + " millions de caractères au plus ; « :script donnees effacer » pour tout effacer)");
                roomChars.merge(room, delta, Long::sum);
            }
            if (!b.containsKey(n)) rowCount.merge(room, 1, Integer::sum);
            b.put(n, json);
        } else {
            String old = b.remove(n);
            if (old != null) {
                rowCount.merge(room, -1, Integer::sum);
                if (db != null) roomChars.merge(room, (long) -old.length(), Long::sum);
            }
        }
        if (db != null) pending.put(room + ":" + player + ":" + n, new Object[] {room, player, n, json, playerName == null ? "" : playerName});
    }

    private long chars(int room) {
        return roomChars.computeIfAbsent(room, r -> {
            try (Connection c = db.get(); PreparedStatement ps = c.prepareStatement("SELECT COALESCE(SUM(LENGTH(v)), 0) FROM roomscript_data WHERE room_id = ?")) {
                ps.setInt(1, r);
                try (ResultSet rs = ps.executeQuery()) {
                    return rs.next() ? rs.getLong(1) : 0L;
                }
            } catch (Exception e) {
                return 0L;
            }
        });
    }

    private int rows(int room) {
        return rowCount.computeIfAbsent(room, r -> {
            try (Connection c = db.get(); PreparedStatement ps = c.prepareStatement("SELECT COUNT(*) FROM roomscript_data WHERE room_id = ?")) {
                ps.setInt(1, r);
                try (ResultSet rs = ps.executeQuery()) {
                    return rs.next() ? rs.getInt(1) : 0;
                }
            } catch (Exception e) {
                return 0;
            }
        });
    }

    /** Les meilleurs joueurs pour une clé (valeurs numériques) : [[nom, valeur], …]. */
    List<Object> ranking(int room, String k, int n, boolean asc, int line) {
        String key = key(k, line);
        List<Object> out = Engine.newList();
        if (db == null) {
            // en mémoire (tests) : on trie ce qu'on a
            List<Object[]> rows = new ArrayList<>();
            ConcurrentHashMap<Integer, Map<String, String>> r = cache.get(room);
            if (r != null) for (Map.Entry<Integer, Map<String, String>> en : r.entrySet()) {
                if (en.getKey() == 0) continue;
                Object v = load(room, en.getKey(), key, line);
                if (v instanceof Double d) rows.add(new Object[] {"joueur " + en.getKey(), d});
            }
            rows.sort((a, b) -> asc ? Double.compare((Double) a[1], (Double) b[1]) : Double.compare((Double) b[1], (Double) a[1]));
            for (Object[] row : rows.subList(0, Math.min(n, rows.size()))) out.add(pair(row[0], row[1]));
            return out;
        }
        String ck = room + ":" + key + ":" + n + ":" + asc;
        Object[] hit = rankCache.get(ck);
        if (hit != null && System.currentTimeMillis() - (long) hit[0] < 2000) {
            for (Object o : (List<?>) hit[1]) out.add(o instanceof List<?> l ? pair(l.get(0), l.get(1)) : o);
            return out;
        }
        if (rankCache.size() > 2000) rankCache.clear();
        flush(room); // ce qui vient d'être sauvé compte
        try (Connection c = db.get();
                PreparedStatement ps = c.prepareStatement("SELECT pname, num FROM roomscript_data WHERE room_id = ? AND k = ? AND player_id > 0 "
                        + "AND num IS NOT NULL ORDER BY num " + (asc ? "ASC" : "DESC") + " LIMIT ?")) {
            ps.setInt(1, room);
            ps.setString(2, key);
            ps.setInt(3, n);
            try (ResultSet rs = ps.executeQuery()) {
                while (rs.next()) out.add(pair(rs.getString(1), rs.getDouble(2)));
            }
        } catch (Exception e) {
            LOGGER.error("RoomScript : classement", e);
            throw new ScriptError(line, "classement indisponible pour l'instant");
        }
        rankCache.put(ck, new Object[] {System.currentTimeMillis(), new ArrayList<>(out)});
        return out;
    }

    private static List<Object> pair(Object a, Object b) {
        List<Object> p = Engine.newList();
        p.add(a);
        p.add(b);
        return p;
    }

    // --- écriture en base ----------------------------------------------------------------------------
    /** Écrit ce qui attend (toutes les rooms, ou une seule). */
    synchronized void flush(Integer onlyRoom) {
        if (db == null || pending.isEmpty()) return;
        List<Object[]> batch = new ArrayList<>();
        for (Map.Entry<String, Object[]> e : pending.entrySet()) {
            if (onlyRoom != null && !onlyRoom.equals(e.getValue()[0])) continue;
            if (pending.remove(e.getKey(), e.getValue())) batch.add(e.getValue());
        }
        if (batch.isEmpty()) return;
        try (Connection c = db.get();
                PreparedStatement up = c.prepareStatement("INSERT INTO roomscript_data (room_id, player_id, k, v, num, pname, updated_at) "
                        + "VALUES (?, ?, ?, ?, ?, ?, UNIX_TIMESTAMP()) ON DUPLICATE KEY UPDATE v = VALUES(v), num = VALUES(num), "
                        + "pname = IF(VALUES(pname) = '', pname, VALUES(pname)), updated_at = VALUES(updated_at)");
                PreparedStatement del = c.prepareStatement("DELETE FROM roomscript_data WHERE room_id = ? AND player_id = ? AND k = ?")) {
            for (Object[] w : batch) {
                if (w[3] == null) {
                    del.setInt(1, (Integer) w[0]);
                    del.setInt(2, (Integer) w[1]);
                    del.setString(3, (String) w[2]);
                    del.addBatch();
                } else {
                    up.setInt(1, (Integer) w[0]);
                    up.setInt(2, (Integer) w[1]);
                    up.setString(3, (String) w[2]);
                    up.setString(4, (String) w[3]);
                    Double num = null;
                    try {
                        JsonElement je = JsonParser.parseString((String) w[3]);
                        if (je.isJsonPrimitive() && je.getAsJsonPrimitive().isNumber()) num = je.getAsDouble();
                    } catch (Exception ignored) {
                    }
                    if (num == null) up.setNull(5, java.sql.Types.DOUBLE);
                    else up.setDouble(5, num);
                    up.setString(6, (String) w[4]);
                    up.addBatch();
                }
            }
            up.executeBatch();
            del.executeBatch();
        } catch (Exception e) {
            LOGGER.error("RoomScript : écriture des données ({} en attente remises)", batch.size(), e);
            // on les remet, sauf si une écriture plus récente de la même clé est arrivée entre-temps
            for (Object[] w : batch) pending.putIfAbsent(w[0] + ":" + w[1] + ":" + w[2], w);
        }
    }

    /** :script donnees effacer */
    int wipe(int room) {
        flush(room);
        cache.remove(room);
        rowCount.remove(room);
        roomChars.remove(room);
        if (db == null) return 0;
        try (Connection c = db.get(); PreparedStatement ps = c.prepareStatement("DELETE FROM roomscript_data WHERE room_id = ?")) {
            ps.setInt(1, room);
            return ps.executeUpdate();
        } catch (Exception e) {
            LOGGER.error("RoomScript : effacement des données", e);
            return -1;
        }
    }

    /** Nombre de données gardées pour une room (joueurs, room). */
    int[] count(int room) {
        flush(room);
        if (db == null) return new int[] {0, 0};
        try (Connection c = db.get();
                PreparedStatement ps = c.prepareStatement("SELECT COUNT(*), COUNT(DISTINCT player_id) FROM roomscript_data WHERE room_id = ?")) {
            ps.setInt(1, room);
            try (ResultSet rs = ps.executeQuery()) {
                return rs.next() ? new int[] {rs.getInt(1), rs.getInt(2)} : new int[] {0, 0};
            }
        } catch (Exception e) {
            return new int[] {-1, -1};
        }
    }

    /** Une room qui se décharge : on écrit et on oublie son cache. */
    void forget(int room) {
        flush(room);
        cache.remove(room);
        rowCount.remove(room);
        roomChars.remove(room);
    }

    Map<String, Integer> debugSizes() {
        Map<String, Integer> m = new HashMap<>();
        m.put("pending", pending.size());
        m.put("rooms", cache.size());
        return m;
    }
}
