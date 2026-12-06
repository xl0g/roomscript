package roomscript;

import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.ResultSetMetaData;
import java.sql.Statement;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import polaris.Emulator;
import polaris.hotel.items.Item;
import polaris.hotel.permissions.Rank;

/**
 * Ce qu'un script a le droit de faire, d'après le PROPRIÉTAIRE de la room (son rang, son HC, ce qu'il possède) et le
 * catalogue de l'hôtel :
 * <ul>
 *   <li>utiliser RoomScript : la permission {@code acc_roomscript} de son rang ;</li>
 *   <li>poser un furni : il doit pouvoir l'acheter au catalogue (page visible pour son rang, HC si la page l'est, pas
 *       une édition limitée), sinon en posséder au moins autant que le script en pose ; et seulement les furnis sans
 *       interaction sensible (pas de téléporteur, distributeur, cadeau, vêtement, wired…) ;</li>
 *   <li>donner un effet : pas un effet bloqué pour son rang, et un effet qu'il possède, qu'il peut acheter au catalogue,
 *       ou que son rang peut se donner avec :enable ;</li>
 *   <li>créer des bots : son rang doit avoir accès à la page Bots du catalogue ; au plus {@code roomscript.bots.max}
 *       (60 avec acc_unlimited_bots) ; jamais le nom d'un joueur existant.</li>
 * </ul>
 */
final class Policy {
    private static final Logger LOGGER = LoggerFactory.getLogger("RoomScript");
    static final String PERMISSION = "acc_roomscript";
    /** Ajouter des images et des sons à la bibliothèque, et en utiliser par adresse (https://…) dans ses scripts. */
    static final String MEDIA_PERMISSION = "acc_roomscript_media";
    static final Set<String> SAFE_INTERACTIONS = Set.of("default", "multiheight", "gate", "pressureplate", "dice",
            "game_upcounter", "battlebanzai_tile", "freeze_tile", "colorwheel", "obstacle", "roller", "bed", "water",
            "water_item", "recolorable", "football");
    private static final long CATALOG_TTL_MS = 5 * 60_000L;

    record Owner(int id, String name, int rank, boolean hc) {}

    /** Une offre du catalogue : rang minimum et HC exigé (pages parentes comprises). */
    private record Offer(int minRank, boolean hc) {}

    private volatile Map<Integer, List<Offer>> offers = Map.of();
    private volatile Map<String, Integer> effectItems = Map.of();   // avatar_effectN → id du furni
    private volatile Offer botsPage;
    private volatile long loadedAt;
    private final Map<Integer, Map<String, Boolean>> permCache = new ConcurrentHashMap<>();

    // --- permission acc_roomscript --------------------------------------------------------------
    /**
     * Crée les permissions si elles n'existent pas encore : acc_roomscript ouverte à tous les rangs ; acc_roomscript_media
     * donnée aux mêmes rangs que acc_ads_background (les fonds de room à image externe), sinon au rang le plus haut seulement.
     */
    void installPermission() {
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection(); Statement s = c.createStatement()) {
            List<String> ranks = new ArrayList<>();
            try (ResultSet rs = s.executeQuery("SELECT * FROM permission_definitions LIMIT 1")) {
                ResultSetMetaData md = rs.getMetaData();
                for (int i = 1; i <= md.getColumnCount(); i++)
                    if (md.getColumnName(i).startsWith("rank_")) ranks.add(md.getColumnName(i));
            }
            if (!exists(s, PERMISSION)) {
                List<Integer> all = new ArrayList<>();
                for (int i = 0; i < ranks.size(); i++) all.add(1);
                insert(s, PERMISSION, "RoomScript : écrire et lancer des scripts dans ses rooms", ranks, all);
                LOGGER.info("RoomScript : permission {} créée (tous les rangs ; à régler dans permission_definitions)", PERMISSION);
            }
            if (!exists(s, MEDIA_PERMISSION)) {
                List<Integer> vals = new ArrayList<>();
                boolean copied = false;
                try (ResultSet rs = s.executeQuery("SELECT * FROM permission_definitions WHERE permission_key = 'acc_ads_background'")) {
                    if (rs.next()) {
                        for (String r : ranks) vals.add(rs.getInt(r) > 0 ? 1 : 0);
                        copied = true;
                    }
                }
                if (!copied) {
                    int top = -1, topIdx = -1;
                    for (int i = 0; i < ranks.size(); i++) {
                        try {
                            int n = Integer.parseInt(ranks.get(i).substring(5));
                            if (n > top) {
                                top = n;
                                topIdx = i;
                            }
                        } catch (NumberFormatException ignored) {
                        }
                        vals.add(0);
                    }
                    if (topIdx >= 0) vals.set(topIdx, 1);
                }
                insert(s, MEDIA_PERMISSION, "RoomScript : images et sons (bibliothèque, adresses https:// dans les scripts)", ranks, vals);
                LOGGER.info("RoomScript : permission {} créée ({})", MEDIA_PERMISSION,
                        copied ? "mêmes rangs que acc_ads_background" : "rang le plus haut seulement");
            }
        } catch (Exception e) {
            LOGGER.error("RoomScript : création des permissions", e);
        }
    }

    private static boolean exists(Statement s, String key) throws Exception {
        try (ResultSet rs = s.executeQuery("SELECT 1 FROM permission_definitions WHERE permission_key = '" + key + "'")) {
            return rs.next();
        }
    }

    private static void insert(Statement s, String key, String comment, List<String> ranks, List<Integer> vals) throws Exception {
        StringBuilder sql = new StringBuilder("INSERT INTO permission_definitions (permission_key, max_value, comment");
        for (String r : ranks) sql.append(", ").append(r);
        sql.append(") VALUES ('").append(key).append("', 1, '").append(comment.replace("'", "''")).append("'");
        for (int v : vals) sql.append(", ").append(v);
        s.executeUpdate(sql.append(")").toString());
    }

    /** La permission d'un rang, lue en base (le rang peut appartenir à un joueur hors ligne). */
    private volatile long permLoadedAt = System.currentTimeMillis();

    boolean rankAllows(int rank, String key) {
        if (System.currentTimeMillis() - permLoadedAt > 60_000) {   // une permission retirée compte au bout d'une minute
            permCache.clear();
            permLoadedAt = System.currentTimeMillis();
        }
        return permCache.computeIfAbsent(rank, r -> new ConcurrentHashMap<>()).computeIfAbsent(key, k -> {
            try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                    PreparedStatement ps = c.prepareStatement("SELECT * FROM permission_definitions WHERE permission_key = ?")) {
                ps.setString(1, k);
                try (ResultSet rs = ps.executeQuery()) {
                    if (!rs.next()) return k.equals(PERMISSION); // pas définie : RoomScript reste ouvert
                    return rs.getInt("rank_" + rank) > 0;
                }
            } catch (Exception e) {
                return k.equals(PERMISSION);
            }
        });
    }

    void clearCaches() {
        permCache.clear();
        loadedAt = 0;
    }

    // --- le propriétaire ------------------------------------------------------------------------
    Owner owner(int userId) {
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection()) {
            int rank = 1;
            String name = "?";
            try (PreparedStatement ps = c.prepareStatement("SELECT username, `rank` FROM users WHERE id = ?")) {
                ps.setInt(1, userId);
                try (ResultSet rs = ps.executeQuery()) {
                    if (rs.next()) {
                        name = rs.getString(1);
                        rank = rs.getInt(2);
                    }
                }
            }
            boolean hc = false;
            try (PreparedStatement ps = c.prepareStatement("SELECT 1 FROM users_subscriptions WHERE user_id = ? AND active = 1 "
                    + "AND subscription_type IN ('HABBO_CLUB', 'habbo_club') AND timestamp_start + duration > UNIX_TIMESTAMP() LIMIT 1")) {
                ps.setInt(1, userId);
                try (ResultSet rs = ps.executeQuery()) {
                    hc = rs.next();
                }
            }
            return new Owner(userId, name, rank, hc);
        } catch (Exception e) {
            LOGGER.error("RoomScript : lecture du propriétaire {}", userId, e);
            return new Owner(userId, "?", 1, false);
        }
    }

    // --- le catalogue -------------------------------------------------------------------------
    private record Page(int parent, int minRank, boolean visible, boolean enabled, boolean hc, String layout) {}

    private synchronized void loadCatalog() {
        if (System.currentTimeMillis() - loadedAt < CATALOG_TTL_MS) return;
        Map<Integer, Page> pages = new HashMap<>();
        Map<Integer, List<Offer>> off = new HashMap<>();
        Map<String, Integer> effects = new HashMap<>();
        Offer bots = null;
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection(); Statement s = c.createStatement()) {
            try (ResultSet rs = s.executeQuery("SELECT id, parent_id, min_rank, visible, enabled, club_only, page_layout FROM catalog_pages")) {
                while (rs.next())
                    pages.put(rs.getInt(1), new Page(rs.getInt(2), rs.getInt(3), "1".equals(rs.getString(4)),
                            "1".equals(rs.getString(5)), "1".equals(rs.getString(6)), rs.getString(7)));
            }
            // les exigences d'une page cumulent celles de ses parents
            Map<Integer, Offer> pageReq = new HashMap<>();
            for (Map.Entry<Integer, Page> en : pages.entrySet()) {
                int minRank = 0;
                boolean hc = false, ok = true;
                Set<Integer> seen = new HashSet<>();
                Page p = en.getValue();
                int id = en.getKey();
                while (p != null && seen.add(id)) {
                    // un dossier parent peut être « enabled = 0 » (on ne clique pas dessus) : seule sa visibilité compte
                    if (!p.visible() || (id == en.getKey() && !p.enabled())) ok = false;
                    minRank = Math.max(minRank, p.minRank());
                    hc |= p.hc();
                    id = p.parent();
                    p = pages.get(id);
                }
                if (ok) pageReq.put(en.getKey(), new Offer(minRank, hc));
                if (ok && "bots".equals(en.getValue().layout())) {
                    Offer o = new Offer(minRank, hc);
                    if (bots == null || o.minRank() < bots.minRank()) bots = o;
                }
            }
            try (ResultSet rs = s.executeQuery("SELECT item_ids, page_id, limited_stack, club_only FROM catalog_items")) {
                while (rs.next()) {
                    Offer page = pageReq.get(rs.getInt(2));
                    if (page == null || rs.getInt(3) > 0) continue; // page cachée ou édition limitée
                    Offer o = new Offer(page.minRank(), page.hc() || "1".equals(rs.getString(4)));
                    for (String part : rs.getString(1).split("[,;:]")) {
                        try {
                            off.computeIfAbsent(Integer.parseInt(part.trim()), k -> new ArrayList<>()).add(o);
                        } catch (NumberFormatException ignored) {
                        }
                    }
                }
            }
            try (ResultSet rs = s.executeQuery("SELECT id, item_name FROM items_base WHERE item_name LIKE 'avatar\\\\_effect%'")) {
                while (rs.next()) effects.put(rs.getString(2), rs.getInt(1));
            }
        } catch (Exception e) {
            LOGGER.error("RoomScript : lecture du catalogue", e);
            return;
        }
        offers = off;
        effectItems = effects;
        botsPage = bots;
        loadedAt = System.currentTimeMillis();
    }

    private boolean buyable(Owner o, int itemId) {
        loadCatalog();
        List<Offer> list = offers.get(itemId);
        if (list == null) return false;
        for (Offer of : list) if (o.rank() >= of.minRank() && (!of.hc() || o.hc())) return true;
        return false;
    }

    private int owned(Owner o, String table, String column, int value) {
        String sql = table.equals("items") ? "SELECT COUNT(*) FROM items WHERE user_id = ? AND item_id = ?"
                : "SELECT COUNT(*) FROM users_effects WHERE user_id = ? AND effect = ?";
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection(); PreparedStatement ps = c.prepareStatement(sql)) {
            ps.setInt(1, o.id());
            ps.setInt(2, value);
            try (ResultSet rs = ps.executeQuery()) {
                return rs.next() ? rs.getInt(1) : 0;
            }
        } catch (Exception e) {
            return 0;
        }
    }

    // --- les règles ---------------------------------------------------------------------------
    /** Null si le script peut poser ce furni (en plus des {@code alreadyPlaced} du même type), sinon la raison. */
    String checkFurni(Owner o, Item base, int alreadyPlaced) {
        String inter = base.getInteractionType() == null ? "default" : base.getInteractionType().getName().toLowerCase();
        if (!SAFE_INTERACTIONS.contains(inter))
            return "« " + base.getName() + " » a une interaction (" + inter + ") qu'un script ne peut pas poser";
        if (buyable(o, base.getId())) return null;
        int have = owned(o, "items", "item_id", base.getId());
        if (have > alreadyPlaced) return null;
        return "« " + base.getName() + " » n'est pas en vente au catalogue pour le rang de " + o.name()
                + (o.hc() ? "" : " (ou réservé HC)") + " : il faut en posséder au moins " + (alreadyPlaced + 1)
                + " (" + have + " possédé" + (have > 1 ? "s" : "") + ")";
    }

    String checkEffect(Owner o, int effectId) {
        if (effectId <= 0) return null;
        try {
            if (Emulator.getGameEnvironment().getPermissionsManager().isEffectBlocked(effectId, o.rank()))
                return "l'effet " + effectId + " est réservé à d'autres rangs";
        } catch (Exception ignored) {
        }
        if (rankAllows(o.rank(), "cmd_enable")) return null;
        loadCatalog();
        Integer item = effectItems.get("avatar_effect" + effectId);
        if (item != null && buyable(o, item)) return null;
        if (owned(o, "effects", "effect", effectId) > 0) return null;
        return "l'effet " + effectId + " n'est ni en vente pour " + o.name() + " ni dans ses effets";
    }

    int maxBots(Owner o) {
        int max = 40;
        try {
            max = Emulator.getConfig().getInt("roomscript.bots.max", 40);
        } catch (Exception ignored) {
        }
        if (rankAllows(o.rank(), "acc_unlimited_bots")) max = Engine.MAX_BOTS;
        return Math.min(max, Engine.MAX_BOTS);
    }

    String checkBot(Owner o, String name, int current) {
        loadCatalog();
        Offer bots = botsPage;
        if (bots != null && (o.rank() < bots.minRank() || (bots.hc() && !o.hc())))
            return "le rang de " + o.name() + " n'a pas accès aux bots du catalogue";
        int max = maxBots(o);
        if (current >= max) return "trop de bots (" + max + " au plus pour " + o.name() + ")";
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                PreparedStatement ps = c.prepareStatement("SELECT 1 FROM users WHERE username = ? LIMIT 1")) {
            ps.setString(1, name);
            try (ResultSet rs = ps.executeQuery()) {
                if (rs.next()) return "un bot ne peut pas porter le nom d'un joueur (« " + name + " »)";
            }
        } catch (Exception ignored) {
        }
        return null;
    }

    /** Le nom d'un bot passé au filtre de mots de l'hôtel. */
    static String cleanName(String name) {
        try {
            return Emulator.getGameEnvironment().getWordFilter().filter(name, null);
        } catch (Exception e) {
            return name;
        }
    }

    String describe(Owner o) {
        return "Le script agit avec les droits du propriétaire " + o.name() + " (rang " + o.rank() + (o.hc() ? ", HC" : "")
                + ") : il peut poser les furnis qu'il pourrait acheter au catalogue (sans interaction spéciale), et les "
                + "autres (rares, LTD, staff) seulement s'il en possède assez ; il peut donner les effets permis à son rang ; "
                + "au plus " + maxBots(o) + " bots.";
    }
}
