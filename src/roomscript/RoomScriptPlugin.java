package roomscript;

import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.Statement;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Deque;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.TimeUnit;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import io.netty.buffer.ByteBuf;
import polaris.Emulator;
import polaris.messages.ICallable;
import polaris.messages.incoming.Incoming;
import polaris.hotel.permissions.Rank;
import polaris.hotel.rooms.Room;
import polaris.hotel.rooms.RoomChatMessage;
import polaris.hotel.rooms.RoomChatMessageBubbles;
import polaris.hotel.rooms.RoomChatType;
import polaris.hotel.users.User;
import polaris.hotel.users.UserItem;
import polaris.plugin.EventHandler;
import polaris.plugin.EventListener;
import polaris.plugin.PluginChannel;
import polaris.plugin.PolarisPlugin;
import polaris.plugin.events.furniture.FurnitureToggleEvent;
import polaris.plugin.events.rooms.RoomLoadedEvent;
import polaris.plugin.events.rooms.RoomUnloadingEvent;
import polaris.plugin.events.users.UserEnterRoomEvent;
import polaris.plugin.events.users.UserExitRoomEvent;
import polaris.plugin.events.users.UserPluginChannelEvent;
import polaris.plugin.events.users.UserTakeStepEvent;
import polaris.plugin.events.users.UserTalkEvent;
import roomscript.Values.Furni;

/**
 * RoomScript : un langage de script pour les rooms, édité dans le jeu (bouton « Script ») et exécuté par l'émulateur.
 */
public class RoomScriptPlugin extends PolarisPlugin implements EventListener {
    private static final Logger LOGGER = LoggerFactory.getLogger("RoomScript");
    static final String CHANNEL = "roomscript";
    static final int MAX_SOURCE = 100_000;
    static final int CHUNK = 6000;
    /** Le temps d'un pas : « quand marche sur » part quand l'avatar arrive sur la case. */
    static final long STEP_MS = 480;

    private ScheduledExecutorService scheduler;
    private final Policy policy = new Policy();
    private final Media media = new Media();
    private final Store store = new Store(() -> Emulator.getDatabase().getDataSource().getConnection());
    final Fresque fresque = new Fresque(this);

    Fresque fresque() {
        return fresque;
    }

    Media media() {
        return media;
    }

    Store store() {
        return store;
    }

    Policy policy() {
        return policy;
    }
    private final ConcurrentHashMap<Integer, Engine> engines = new ConcurrentHashMap<>();
    /** room → tag → ids des furnis */
    private final ConcurrentHashMap<Integer, Map<String, Set<Integer>>> tags = new ConcurrentHashMap<>();
    /** user → tag en cours de pose (« - » : on retire) */
    private final ConcurrentHashMap<Integer, String> tagMode = new ConcurrentHashMap<>();
    /** room → joueurs qui ont l'éditeur ouvert */
    private final ConcurrentHashMap<Integer, Set<Integer>> editors = new ConcurrentHashMap<>();
    /** joueurs qui ont la fenêtre de l'éditeur ouverte (quelle que soit la room) */
    private final Set<Integer> openEditors = ConcurrentHashMap.newKeySet();
    private final ConcurrentHashMap<Integer, String[]> uploads = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<Integer, Deque<String[]>> logs = new ConcurrentHashMap<>();

    /** Clic simple sur un avatar / bot, ou sur un furni : on lit l'id sans consommer le paquet. */
    private final ICallable clickUser = h -> onClickPacket(h, true);
    private final ICallable clickFurni = h -> onClickPacket(h, false);
    /** Un clic sur le sol : le client demande à marcher vers une case. Le script peut l'empêcher (marcher_au_clic faux). */
    private final ICallable walk = this::onWalkPacket;

    private void onWalkPacket(polaris.messages.incoming.MessageHandler h) {
        try {
            User u = h.client == null ? null : h.client.getUser();
            if (u == null) return;
            Room room = u.getUserInfo().getCurrentRoom();
            if (room == null) return;
            Engine e = engines.get(room.getId());
            if (e == null) return;
            ByteBuf b = h.packet.getBuffer();
            if (b.readableBytes() < 8) return;
            int x = b.getInt(b.readerIndex()), y = b.getInt(b.readerIndex() + 4);
            if (e.onClickTile(u, x, y)) h.isCancelled = true;
        } catch (Exception ex) {
            LOGGER.debug("roomscript clic sur le sol", ex);
        }
    }

    private void onClickPacket(polaris.messages.incoming.MessageHandler h, boolean unit) {
        try {
            User u = h.client == null ? null : h.client.getUser();
            if (u == null) return;
            Room room = u.getUserInfo().getCurrentRoom();
            if (room == null) return;
            Engine e = engines.get(room.getId());
            if (e == null) return;
            ByteBuf b = h.packet.getBuffer();
            if (b.readableBytes() < 4) return;
            int id = b.getInt(b.readerIndex());
            if (unit) {
                e.onClickUnit(u, id);
            } else if (id > 0) {
                UserItem item = room.getUserItem(id);
                if (item != null) e.onClick(u, item);
            }
        } catch (Exception ex) {
            LOGGER.debug("roomscript clic", ex);
        }
    }

    private volatile boolean clicksHooked;

    private synchronized void hookClicks() {
        if (clicksHooked || Emulator.getGameServer() == null) return;
        Emulator.getGameServer().getPacketManager().registerCallable(Incoming.ClickUserEvent, clickUser);
        Emulator.getGameServer().getPacketManager().registerCallable(Incoming.ClickFurniEvent, clickFurni);
        Emulator.getGameServer().getPacketManager().registerCallable(Incoming.RoomUserWalkEvent, walk);
        clicksHooked = true;
        LOGGER.info("RoomScript : clics sur les avatars, bots et furnis branchés");
    }

    @EventHandler
    public void onEmulatorLoaded(polaris.plugin.events.emulator.EmulatorLoadedEvent event) {
        hookClicks();
    }

    ScheduledExecutorService scheduler() {
        return scheduler;
    }

    // --- cycle de vie du plugin ---------------------------------------------------------------
    @Override
    public void onEnable() throws Exception {
        scheduler = Executors.newScheduledThreadPool(2, r -> {
            Thread t = new Thread(r, "roomscript-timer");
            t.setDaemon(true);
            return t;
        });
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection(); Statement s = c.createStatement()) {
            s.execute("CREATE TABLE IF NOT EXISTS roomscript_scripts (room_id INT NOT NULL PRIMARY KEY, "
                    + "source MEDIUMTEXT NOT NULL, enabled TINYINT(1) NOT NULL DEFAULT 1, updated_at INT NOT NULL DEFAULT 0) "
                    + "ENGINE=InnoDB DEFAULT CHARSET=utf8mb4");
            s.execute("CREATE TABLE IF NOT EXISTS roomscript_tags (room_id INT NOT NULL, item_id INT NOT NULL, "
                    + "tag VARCHAR(64) NOT NULL, PRIMARY KEY (item_id, tag), KEY room_id (room_id)) "
                    + "ENGINE=InnoDB DEFAULT CHARSET=utf8mb4");
            s.execute("CREATE TABLE IF NOT EXISTS roomscript_libs (name VARCHAR(64) NOT NULL PRIMARY KEY, owner_id INT NOT NULL, "
                    + "owner_name VARCHAR(64) NOT NULL, room_id INT NOT NULL, source MEDIUMTEXT NOT NULL, "
                    + "updated_at INT NOT NULL DEFAULT 0) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4");
        }
        policy.installPermission();
        media.init();
        store.init();
        fresque.init();
        scheduler.scheduleWithFixedDelay(() -> {
            try {
                fresque.flush();
                store.flush(null);
            } catch (Exception e) {
                LOGGER.error("RoomScript : écriture des données", e);
            }
        }, 2, 2, TimeUnit.SECONDS);
        Emulator.getPluginManager().registerEvents(this, this);
        hookClicks(); // au démarrage le serveur de jeu n'existe pas encore : voir onEmulatorLoaded
        // Au démarrage de l'émulateur les plugins chargent avant les rooms ; lors d'un rechargement, elles sont là.
        if (Emulator.getGameEnvironment() != null && Emulator.getGameEnvironment().getRoomManager() != null) {
            for (Room room : Emulator.getGameEnvironment().getRoomManager().getActiveRooms()) {
                if (room.isLoaded()) startRoom(room, false);
            }
        }
        LOGGER.info("RoomScript prêt : bouton « Script » dans les rooms, commandes :script et :tag");
    }

    @Override
    public void onDisable() throws Exception {
        try {
            if (Emulator.getGameServer() != null) Emulator.getGameServer().getPacketManager().unregisterCallables(Incoming.ClickUserEvent, clickUser);
            if (Emulator.getGameServer() != null) Emulator.getGameServer().getPacketManager().unregisterCallables(Incoming.ClickFurniEvent, clickFurni);
            if (Emulator.getGameServer() != null) Emulator.getGameServer().getPacketManager().unregisterCallables(Incoming.RoomUserWalkEvent, walk);
        } catch (Exception ignored) {
        }
        for (Engine e : engines.values()) e.stop();
        engines.clear();
        store.flush(null);
        fresque.flush();
        if (scheduler != null) scheduler.shutdownNow();
        media.shutdown();
    }

    @Override
    public boolean hasPermission(User user, String key) {
        return false;
    }

    // --- base de données ----------------------------------------------------------------------
    private record Saved(String source, boolean enabled) {}

    private Saved loadScript(int roomId) {
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                PreparedStatement ps = c.prepareStatement("SELECT source, enabled FROM roomscript_scripts WHERE room_id = ?")) {
            ps.setInt(1, roomId);
            try (ResultSet rs = ps.executeQuery()) {
                if (rs.next()) return new Saved(rs.getString(1), rs.getInt(2) != 0);
            }
        } catch (Exception e) {
            LOGGER.error("lecture du script de la room {}", roomId, e);
        }
        return new Saved("", false);
    }

    private void saveScript(int roomId, String source, boolean enabled) throws Exception {
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                PreparedStatement ps = c.prepareStatement("INSERT INTO roomscript_scripts (room_id, source, enabled, updated_at) "
                        + "VALUES (?, ?, ?, UNIX_TIMESTAMP()) ON DUPLICATE KEY UPDATE source = VALUES(source), "
                        + "enabled = VALUES(enabled), updated_at = VALUES(updated_at)")) {
            ps.setInt(1, roomId);
            ps.setString(2, source);
            ps.setInt(3, enabled ? 1 : 0);
            ps.executeUpdate();
        }
    }

    private void setEnabled(int roomId, boolean enabled) {
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                PreparedStatement ps = c.prepareStatement("UPDATE roomscript_scripts SET enabled = ? WHERE room_id = ?")) {
            ps.setInt(1, enabled ? 1 : 0);
            ps.setInt(2, roomId);
            ps.executeUpdate();
        } catch (Exception e) {
            LOGGER.error("roomscript enabled", e);
        }
    }

    private Map<String, Set<Integer>> roomTags(int roomId) {
        return tags.computeIfAbsent(roomId, id -> {
            Map<String, Set<Integer>> m = new ConcurrentHashMap<>();
            try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                    PreparedStatement ps = c.prepareStatement("SELECT item_id, tag FROM roomscript_tags WHERE room_id = ?")) {
                ps.setInt(1, id);
                try (ResultSet rs = ps.executeQuery()) {
                    while (rs.next()) m.computeIfAbsent(rs.getString(2), k -> ConcurrentHashMap.newKeySet()).add(rs.getInt(1));
                }
            } catch (Exception e) {
                LOGGER.error("lecture des tags de la room {}", id, e);
            }
            return m;
        });
    }

    private void storeTag(int roomId, int itemId, String tag, boolean add) {
        String sql = add ? "INSERT IGNORE INTO roomscript_tags (room_id, item_id, tag) VALUES (?, ?, ?)"
                : "DELETE FROM roomscript_tags WHERE room_id = ? AND item_id = ? AND tag = ?";
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection(); PreparedStatement ps = c.prepareStatement(sql)) {
            ps.setInt(1, roomId);
            ps.setInt(2, itemId);
            ps.setString(3, tag);
            ps.executeUpdate();
        } catch (Exception e) {
            LOGGER.error("tag", e);
        }
    }

    /** Les furnis de la room qui portent ce tag (ceux ramassés sont ignorés). */
    List<Furni> taggedFurni(Room room, String tag) {
        List<Furni> out = new ArrayList<>();
        Set<Integer> ids = roomTags(room.getId()).get(tag);
        if (ids == null) return out;
        for (int id : ids) {
            UserItem it = room.getUserItem(id);
            if (it != null) out.add(new Furni(id));
        }
        out.sort((a, b) -> Integer.compare(a.id(), b.id()));
        return out;
    }

    private Map<String, Integer> tagCounts(Room room) {
        Map<String, Integer> out = new TreeMap<>();
        for (String t : roomTags(room.getId()).keySet()) {
            int n = taggedFurni(room, t).size();
            if (n > 0) out.put(t, n);
        }
        return out;
    }

    // --- bibliothèques (importer "nom") ---------------------------------------------------------
    private String[] loadLib(String name) {
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                PreparedStatement ps = c.prepareStatement("SELECT source, owner_name FROM roomscript_libs WHERE name = ?")) {
            ps.setString(1, name);
            try (ResultSet rs = ps.executeQuery()) {
                if (rs.next()) return new String[] {rs.getString(1), rs.getString(2)};
            }
        } catch (Exception e) {
            LOGGER.error("lecture de la bibliothèque {}", name, e);
        }
        return null;
    }

    /** Lit un script et y ajoute les fonctions et constantes des bibliothèques qu'il importe. */
    /** les joueurs dont les tests tournent */
    private final Set<Integer> testing = ConcurrentHashMap.newKeySet();

    Ast.Program compile(String source) {
        try {
            return withImports(Parser.parse(source), new java.util.HashSet<>(), 0);
        } catch (StackOverflowError e) {
            throw new ScriptError(1, "script trop imbriqué (trop de parenthèses ou de blocs les uns dans les autres)");
        }
    }

    private Ast.Program withImports(Ast.Program prog, Set<String> seen, int depth) {
        if (prog.imports().isEmpty()) return prog;
        Map<String, Ast.Func> funcs = new java.util.LinkedHashMap<>();
        List<Ast.Stmt> init = new ArrayList<>();
        for (String name : prog.imports()) {
            if (!seen.add(name)) continue;
            if (depth > 5) throw new ScriptError(1, "trop d'imports en cascade");
            String[] lib = loadLib(name);
            if (lib == null) throw new ScriptError(1, "bibliothèque « " + name + " » introuvable (« :script libs » pour la liste)");
            Ast.Program p;
            try {
                p = withImports(Parser.parse(lib[0]), seen, depth + 1);
            } catch (ScriptError e) {
                throw new ScriptError(1, "dans la bibliothèque « " + name + " », " + e);
            }
            funcs.putAll(p.funcs());
            init.addAll(p.init());
        }
        funcs.putAll(prog.funcs());
        init.addAll(prog.init());
        return new Ast.Program(prog.handlers(), funcs, init, prog.tests(), prog.imports());
    }

    private void publishLib(User u, Room room, String name) {
        String n = Lexer.fold(name).replaceAll("[^a-z0-9_]", "_");
        if (n.isEmpty() || n.length() > 64) {
            tell(u, "Nom de bibliothèque invalide.");
            return;
        }
        String src = loadScript(room.getId()).source();
        if (src.isBlank()) {
            tell(u, "Le script de cette room est vide.");
            return;
        }
        try {
            Parser.parse(src);
        } catch (ScriptError e) {
            tell(u, "Le script a une erreur, corrige-la d'abord : " + e);
            return;
        }
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection()) {
            try (PreparedStatement ps = c.prepareStatement("SELECT owner_id FROM roomscript_libs WHERE name = ?")) {
                ps.setString(1, n);
                try (ResultSet rs = ps.executeQuery()) {
                    if (rs.next() && rs.getInt(1) != u.getUserInfo().getId()) {
                        tell(u, "La bibliothèque « " + n + " » appartient à quelqu'un d'autre : choisis un autre nom.");
                        return;
                    }
                }
            }
            try (PreparedStatement ps = c.prepareStatement("INSERT INTO roomscript_libs (name, owner_id, owner_name, room_id, source, updated_at) "
                    + "VALUES (?, ?, ?, ?, ?, UNIX_TIMESTAMP()) ON DUPLICATE KEY UPDATE room_id = VALUES(room_id), "
                    + "source = VALUES(source), updated_at = VALUES(updated_at)")) {
                ps.setString(1, n);
                ps.setInt(2, u.getUserInfo().getId());
                ps.setString(3, u.getUserInfo().getUsername());
                ps.setInt(4, room.getId());
                ps.setString(5, src);
                ps.executeUpdate();
            }
            tell(u, "Bibliothèque « " + n + " » publiée : dans un autre script, écris « importer \"" + n + "\" » en haut.");
        } catch (Exception e) {
            tell(u, "Publication impossible : " + e.getMessage());
        }
    }

    private String libList() {
        StringBuilder sb = new StringBuilder();
        try (Connection c = Emulator.getDatabase().getDataSource().getConnection();
                PreparedStatement ps = c.prepareStatement("SELECT name, owner_name, source FROM roomscript_libs ORDER BY name LIMIT 100");
                ResultSet rs = ps.executeQuery()) {
            while (rs.next()) {
                String fns = "";
                try {
                    fns = String.join(", ", Parser.parse(rs.getString(3)).funcs().keySet());
                } catch (ScriptError ignored) {
                }
                sb.append("- \"").append(rs.getString(1)).append("\" (par ").append(rs.getString(2)).append(") : ")
                        .append(fns.isEmpty() ? "aucune fonction" : fns).append('\n');
            }
        } catch (Exception e) {
            return "(liste indisponible)";
        }
        return sb.length() == 0 ? "(aucune bibliothèque publiée)" : sb.toString();
    }

    // --- démarrer / arrêter un script ---------------------------------------------------------
    /** (Re)lance le script enregistré de la room ; renvoie l'erreur de syntaxe s'il y en a une. */
    private ScriptError startRoom(Room room, boolean force) {
        Engine old = engines.remove(room.getId());
        if (old != null) old.stop();
        Saved saved = loadScript(room.getId());
        if ((!saved.enabled() && !force) || saved.source().isBlank()) return null;
        Policy.Owner owner = policy.owner(room.getOwnerId());
        if (!policy.rankAllows(owner.rank(), Policy.PERMISSION)) {
            log(room.getId(), "err", "le rang de " + owner.name() + " n'a pas la permission " + Policy.PERMISSION + " : script non lancé");
            return null;
        }
        Ast.Program prog;
        try {
            prog = compile(saved.source());
        } catch (ScriptError e) {
            log(room.getId(), "err", "syntaxe, " + e);
            return e;
        }
        Engine eng = new Engine(this, room, prog);
        eng.owner = owner;
        engines.put(room.getId(), eng);
        eng.start();
        int n = prog.handlers().size();
        log(room.getId(), "ok", "script lancé : " + n + " gestionnaire" + (n > 1 ? "s" : "") + ", "
                + prog.funcs().size() + " fonction" + (prog.funcs().size() > 1 ? "s" : ""));
        return null;
    }

    private void stopRoom(int roomId, String why) {
        Engine e = engines.remove(roomId);
        if (e != null) {
            e.stop();
            log(roomId, "warn", why);
        }
    }

    // --- événements du jeu --------------------------------------------------------------------
    @EventHandler
    public void onRoomLoaded(RoomLoadedEvent event) {
        try {
            startRoom(event.room, false);
        } catch (Exception e) {
            LOGGER.error("roomscript room load", e);
        }
    }

    @EventHandler
    public void onRoomUnloading(RoomUnloadingEvent event) {
        Engine e = engines.remove(event.room.getId());
        if (e != null) e.stop();
        tags.remove(event.room.getId());
        logs.remove(event.room.getId());
        int rid = event.room.getId();
        scheduler.execute(() -> store.forget(rid));
    }

    @EventHandler
    public void onEnter(UserEnterRoomEvent event) {
        User u = event.user;
        Room room = event.room;
        if (openEditors.contains(u.getUserInfo().getId())) {
            // l'éditeur est resté ouvert : il passe au script de la nouvelle room
            scheduler.schedule(() -> refreshEditor(u, room), 1200, TimeUnit.MILLISECONDS);
        }
        Engine e = engines.get(event.room.getId());
        if (e == null) return;
        // l'avatar n'est pas encore posé dans la room quand l'événement part
        scheduler.schedule(() -> {
            if (event.room.getUser(u.getUserInfo().getId()) == null) return;
            sendOverlay(u, e);
            e.spriteSnapshot(u);
            e.sendCostumes(u);
            e.envoyerDoom(u);
            e.envoyerFresques(u);
            e.onEnter(u);
        }, 1000, TimeUnit.MILLISECONDS);
    }

    @EventHandler
    public void onExit(UserExitRoomEvent event) {
        int id = event.user.getUserInfo().getId();
        tagMode.remove(id);
        uploads.remove(id);
        channelRate.remove(id);
        for (Engine e : engines.values()) {
            if (e.present.contains(id)) e.onExit(event.user);
            e.forgetPlayer(id);
        }
        for (Set<Integer> s : editors.values()) s.remove(id);
    }

    @EventHandler
    public void onStep(UserTakeStepEvent event) {
        if (event.fromLocation == null || event.toLocation == null) return;
        Room room = event.user.getUserInfo().getCurrentRoom();
        if (room == null) return;
        Engine e = engines.get(room.getId());
        if (e == null) return;
        User u = event.user;
        int fx = event.fromLocation.x, fy = event.fromLocation.y, tx = event.toLocation.x, ty = event.toLocation.y;
        e.onLeaveTile(u, fx, fy, tx, ty);
        scheduler.schedule(() -> e.onArriveTile(u, fx, fy, tx, ty), STEP_MS, TimeUnit.MILLISECONDS);
    }

    /** un bot créé par un script ne se ramasse pas : il n'existe pas en base, il disparaît avec le script */
    @EventHandler
    public void onBotPickup(polaris.plugin.events.bots.BotPickUpEvent event) {
        for (Engine e : engines.values()) {
            if (e.ownsBot(event.bot)) {
                event.setCancelled(true);
                return;
            }
        }
    }

    @EventHandler
    public void onToggle(FurnitureToggleEvent event) {
        User u = event.user;
        if (u == null || event.furniture == null) return;
        Room room = u.getUserInfo().getCurrentRoom();
        if (room == null || event.furniture.getRoomId() != room.getId()) return;
        String mode = tagMode.get(u.getUserInfo().getId());
        if (mode != null && canEdit(u, room)) {
            event.setCancelled(true);
            tagItem(u, room, event.furniture, mode);
            return;
        }
        // « quand clique » part du clic simple (paquet ClickFurni), pas du double-clic
    }

    @EventHandler
    public void onTalk(UserTalkEvent event) {
        User u = event.user;
        Room room = u.getUserInfo().getCurrentRoom();
        if (room == null) return;
        String text = event.chatMessage.getMessage();
        if (text == null) return;
        String low = text.trim().toLowerCase();
        if (low.equals(":tag") || low.startsWith(":tag ") || low.equals(":tags") || low.equals(":untag")
                || low.equals(":script") || low.startsWith(":script ") || low.equals(":coords")
) {
            event.setCancelled(true);
            chatCommand(u, room, text.trim());
            return;
        }
        Engine e = engines.get(room.getId());
        if (e != null) e.onTalk(u, text);
    }

    // --- commandes de chat --------------------------------------------------------------------
    private boolean canEdit(User u, Room room) {
        if (!(room.isOwner(u) || room.hasRights(u))) return false;
        Rank r = u.getUserInfo().getRank();
        return policy.rankAllows(r == null ? 1 : r.getId(), Policy.PERMISSION);
    }

    void tell(User u, String msg) {
        if (u.getClient() == null || u.getRoomUnit() == null) return;
        u.getClient().sendResponse(new polaris.messages.outgoing.rooms.users.RoomUserWhisperComposer(
                new RoomChatMessage(msg, u.getRoomUnit(), RoomChatMessageBubbles.WIRED)));
    }

    private void chatCommand(User u, Room room, String text) {
        String[] parts = text.split("\\s+", 2);
        String cmd = parts[0].toLowerCase();
        String arg = parts.length > 1 ? parts[1].trim() : "";
        if (cmd.equals(":coords")) {
            tell(u, "Tu es en case(" + u.getRoomUnit().getX() + ", " + u.getRoomUnit().getY() + ")");
            return;
        }
        if (cmd.equals(":script") && arg.toLowerCase().matches("(media|médias?|medias|image|son)(\\s.*)?")) {
            mediaCommand(u, arg);
            return;
        }
        if (!canEdit(u, room)) {
            tell(u, "Seul le propriétaire de la room (ou quelqu'un avec des droits), si son rang a la permission " + Policy.PERMISSION + ", peut faire ça.");
            return;
        }
        switch (cmd) {
            case ":tag" -> setTagMode(u, room, arg);
            case ":untag" -> setTagMode(u, room, "-");
            case ":tags" -> {
                Map<String, Integer> counts = tagCounts(room);
                if (counts.isEmpty()) tell(u, "Aucun tag dans cette room. « :tag nom » puis double-clic sur des furnis.");
                else {
                    StringBuilder sb = new StringBuilder("Tags : ");
                    counts.forEach((k, v) -> sb.append('#').append(k).append(" (").append(v).append(")  "));
                    tell(u, sb.toString().trim());
                }
            }
            case ":script" -> {
                if (Lexer.fold(arg.toLowerCase()).startsWith("donnees")) {
                    if (Lexer.fold(arg.toLowerCase()).matches("donnees\\s+effacer")) {
                        if (!isOwner(u, room)) {
                            tell(u, "Seul le propriétaire de la room peut effacer les données de son script.");
                            return;
                        }
                        int n = store.wipe(room.getId());
                        tell(u, n < 0 ? "Effacement impossible pour l'instant." : n + " donnée(s) gardée(s) par le script de cette room effacée(s).");
                    } else {
                        int[] c = store.count(room.getId());
                        tell(u, "Données gardées par le script de cette room : " + c[0] + " (pour " + c[1] + " joueur(s) ou la room). "
                                + "« :script donnees effacer » pour tout effacer.");
                    }
                    return;
                }
                if (arg.toLowerCase().startsWith("publier ")) {
                    if (!isOwner(u, room)) {
                        tell(u, "Seul le propriétaire de la room peut publier son script comme bibliothèque.");
                        return;
                    }
                    publishLib(u, room, arg.substring(8).trim());
                    return;
                }
                switch (arg.toLowerCase()) {
                    case "stop", "off" -> {
                        if (!isOwner(u, room)) {
                            tell(u, "Seul le propriétaire de la room peut arrêter ou lancer son script.");
                            return;
                        }
                        setEnabled(room.getId(), false);
                        stopRoom(room.getId(), "script arrêté");
                        tell(u, "Script arrêté.");
                    }
                    case "libs", "bibliotheques" -> {
                        for (String l : libList().split("\n")) tell(u, l);
                    }
                    case "start", "on", "relancer" -> {
                        if (!isOwner(u, room)) {
                            tell(u, "Seul le propriétaire de la room peut arrêter ou lancer son script.");
                            return;
                        }
                        setEnabled(room.getId(), true);
                        ScriptError err = startRoom(room, true);
                        tell(u, err == null ? "Script lancé." : "Erreur de syntaxe, " + err);
                    }
                    default -> {
                        editors.computeIfAbsent(room.getId(), k -> ConcurrentHashMap.newKeySet()).add(u.getUserInfo().getId());
                        openEditors.add(u.getUserInfo().getId());
                        JsonObject o = new JsonObject();
                        o.addProperty("t", "open");
                        send(u, o);
                        sendAll(u, room);
                    }
                }
                sendState(room);
            }
            default -> {}
        }
    }

    private void setTagMode(User u, Room room, String tag) {
        int id = u.getUserInfo().getId();
        if (tag.isEmpty()) {
            tagMode.remove(id);
            tell(u, "Mode tag terminé.");
        } else if (tag.equals("-")) {
            tagMode.put(id, "-");
            tell(u, "Mode effacement : double-clique sur un furni pour lui retirer tous ses tags. « :tag » pour finir.");
        } else {
            String t = Lexer.fold(tag.replace("#", "")).replaceAll("[^a-z0-9_]", "_");
            if (t.isEmpty() || t.length() > 64) {
                tell(u, "Nom de tag invalide.");
                return;
            }
            tagMode.put(id, t);
            tell(u, "Mode tag #" + t + " : double-clique sur les furnis à nommer (re-double-clic = retirer). « :tag » pour finir.");
        }
        sendState(room);
    }

    private void tagItem(User u, Room room, UserItem item, String mode) {
        Map<String, Set<Integer>> m = roomTags(room.getId());
        if (mode.equals("-")) {
            List<String> removed = new ArrayList<>();
            for (Map.Entry<String, Set<Integer>> en : m.entrySet()) {
                if (en.getValue().remove(item.getId())) {
                    removed.add("#" + en.getKey());
                    storeTag(room.getId(), item.getId(), en.getKey(), false);
                }
            }
            tell(u, removed.isEmpty() ? "Ce furni n'avait pas de tag." : "Retiré : " + String.join(" ", removed));
        } else {
            Set<Integer> set = m.computeIfAbsent(mode, k -> ConcurrentHashMap.newKeySet());
            boolean added = set.add(item.getId());
            if (!added) set.remove(item.getId());
            storeTag(room.getId(), item.getId(), mode, added);
            int n = taggedFurni(room, mode).size();
            tell(u, (added ? "+ " : "− ") + item.getBaseItem().getName() + " (" + item.getX() + ", " + item.getY() + ") "
                    + (added ? "ajouté à" : "retiré de") + " #" + mode + " → " + n + " furni" + (n > 1 ? "s" : ""));
        }
        sendState(room);
    }

    // --- l'éditeur (canal du plugin) ----------------------------------------------------------
    @EventHandler
    public void onChannel(UserPluginChannelEvent event) {
        if (!CHANNEL.equals(event.channel)) return;
        try {
            onChannel0(event);
        } catch (Exception e) {
            LOGGER.debug("RoomScript : message ignoré ({})", e.toString());
        }
    }

    /** joueur → [début de la fenêtre (ms), messages dans la fenêtre, touches dans la fenêtre] */
    private final ConcurrentHashMap<Integer, long[]> channelRate = new ConcurrentHashMap<>();
    static final int MAX_CHANNEL_PER_SEC = 30, MAX_KEYS_PER_SEC = 12;

    /** 30 messages par seconde au plus par joueur (12 touches de clavier) ; le reste est ignoré */
    private boolean allowChannel(int uid, boolean key) {
        long[] r = channelRate.computeIfAbsent(uid, k -> new long[3]);
        synchronized (r) {
            long now = System.currentTimeMillis();
            if (now - r[0] >= 1000) {
                r[0] = now;
                r[1] = 0;
                r[2] = 0;
            }
            if (++r[1] > MAX_CHANNEL_PER_SEC) return false;
            return !key || ++r[2] <= MAX_KEYS_PER_SEC;
        }
    }

    /** le vrai propriétaire de la room (ou un staff qui a acc_anyroomowner) : lui seul enregistre, lance ou arrête le script */
    private boolean isOwner(User u, Room room) {
        return room.getOwnerId() == u.getUserInfo().getId() || u.hasPermission("acc_anyroomowner");
    }

    private void onChannel0(UserPluginChannelEvent event) {
        User u = event.user;
        Room room = u.getUserInfo().getCurrentRoom();
        if (room == null) return;
        JsonObject in;
        try {
            in = JsonParser.parseString(event.payload).getAsJsonObject();
        } catch (Exception e) {
            return;
        }
        String a = in.has("a") ? in.get("a").getAsString() : "";
        if (!allowChannel(u.getUserInfo().getId(), a.equals("key"))) return;
        if (a.equals("menu")) {
            // un choix dans une fenêtre ouverte par « menu » : tout le monde peut répondre à la sienne
            Engine e = engines.get(room.getId());
            if (e != null && in.has("id") && in.has("i")) {
                String label = in.has("l") ? in.get("l").getAsString() : "";
                e.onMenu(u, in.get("id").getAsString(), in.get("i").getAsInt(), label.length() > 200 ? label.substring(0, 200) : label);
            }
            return;
        }
        if (a.equals("media")) {
            // un client demande le contenu d'images ou de sons qu'un panneau, un son ou la musique lui montrent
            onMediaRequest(u, room, in);
            return;
        }
        if (a.equals("fq") || a.equals("fqi") || a.equals("fqt")) {
            Engine e = engines.get(room.getId());
            Fresque.F f = e == null || !in.has("id") ? null : e.fresques.get(in.get("id").getAsInt());
            if (f == null) return;
            try {
                int[] p = fresque.onChannel(u, e, f, a, in);
                if (p != null) e.onPeint(u, f.item, p[0], p[1], p[2]);
            } catch (Exception ignored) {
            }
            return;
        }
        if (a.equals("q3")) {
            // le joueur aux commandes de DOOM se lève (Échap)
            Engine e = engines.get(room.getId());
            if (e == null) return;
            try {
                e.onQuitter3d(u);
            } catch (Exception ignored) {
            }
            return;
        }
        if (a.equals("dm")) {
            // Doom : les commandes du joueur aux commandes (vérifiées par le moteur du script)
            Engine e = engines.get(room.getId());
            try {
                if (e != null && in.has("c")) e.onDoomCmds(u, in.get("s").getAsInt(), in.get("i").getAsInt(), in.get("c").getAsString());
            } catch (Exception ignored) {
            }
            return;
        }
        if (a.equals("sprite")) {
            // un clic sur un sprite cliquable (vérifié : il existe, il est cliquable et ce joueur le voit)
            Engine e = engines.get(room.getId());
            try {
                if (e != null && in.has("i")) e.onClickSprite(u, in.get("i").getAsInt());
            } catch (Exception ignored) {
            }
            return;
        }
        if (a.equals("key")) {
            // une touche du clavier : tout le monde peut jouer, pas besoin de droits
            Engine e = engines.get(room.getId());
            if (e != null && in.has("k")) e.onKey(u, in.get("k").getAsString());
            return;
        }
        if (!canEdit(u, room)) {
            if (a.equals("open")) openEditors.add(u.getUserInfo().getId());
            if (a.equals("close")) openEditors.remove(u.getUserInfo().getId());
            send(u, roomMsg(room, false));
            return;
        }
        int uid = u.getUserInfo().getId();
        LOGGER.debug("éditeur : {} « {} » dans la room {}", u.getUserInfo().getUsername(), a, room.getId());
        switch (a) {
            case "open" -> {
                openEditors.add(uid);
                editors.computeIfAbsent(room.getId(), k -> ConcurrentHashMap.newKeySet()).add(uid);
                sendAll(u, room);
            }
            case "close" -> {
                openEditors.remove(uid);
                Set<Integer> s = editors.get(room.getId());
                if (s != null) s.remove(uid);
                tagMode.remove(uid);
            }
            case "export" -> sendExport(u, room);
            case "check", "test" -> {
                String source = receive(uid, in);
                LOGGER.debug("RoomScript {} : source reçue = {} ({} caractères)", a, source != null,
                        source == null ? 0 : source.length());
                if (source == null) return;
                try {
                    if (a.equals("check")) checkSource(u, room, source, true);
                    else runTests(u, room, source);
                } catch (Throwable t) {
                    LOGGER.error("RoomScript {} : erreur", a, t);
                    sendLog(u, "err", "erreur interne pendant « " + a + " » : " + t);
                }
            }
            case "save" -> {
                String source = receive(uid, in);
                if (source == null) return;
                JsonObject res = new JsonObject();
                res.addProperty("t", "saved");
                if (!isOwner(u, room)) {
                    // le script tourne avec les droits du propriétaire : quelqu'un qui a seulement les droits dans la room
                    // ne doit pas pouvoir s'en servir
                    res.addProperty("ok", false);
                    res.addProperty("msg", "seul le propriétaire de la room peut enregistrer et lancer son script (tu peux le vérifier et le tester)");
                    send(u, res);
                    return;
                }
                if (source.length() > MAX_SOURCE) {
                    res.addProperty("ok", false);
                    res.addProperty("msg", "script trop long (" + MAX_SOURCE + " caractères max)");
                    send(u, res);
                    return;
                }
                try {
                    saveScript(room.getId(), source, true);
                } catch (Exception e) {
                    res.addProperty("ok", false);
                    res.addProperty("msg", "enregistrement impossible : " + e.getMessage());
                    send(u, res);
                    return;
                }
                ScriptError err;
                if (source.isBlank()) {
                    stopRoom(room.getId(), "script vide : arrêté");
                    err = null;
                } else {
                    err = startRoom(room, true);
                    if (err == null) checkSource(u, room, source, false);
                }
                res.addProperty("ok", err == null);
                if (err != null) {
                    res.addProperty("line", err.line);
                    res.addProperty("msg", err.getMessage());
                }
                send(u, res);
                sendState(room);
            }
            case "stop" -> {
                if (!isOwner(u, room)) return;
                setEnabled(room.getId(), false);
                stopRoom(room.getId(), "script arrêté");
                sendState(room);
            }
            case "start" -> {
                if (!isOwner(u, room)) return;
                setEnabled(room.getId(), true);
                ScriptError err = startRoom(room, true);
                if (err != null) {
                    JsonObject res = new JsonObject();
                    res.addProperty("t", "saved");
                    res.addProperty("ok", false);
                    res.addProperty("line", err.line);
                    res.addProperty("msg", err.getMessage());
                    send(u, res);
                }
                sendState(room);
            }
            case "tagmode" -> setTagMode(u, room, in.has("tag") ? in.get("tag").getAsString().trim() : "");
            default -> {}
        }
    }

    /** Un texte envoyé en morceaux par l'éditeur ; null tant qu'il manque des morceaux. */
    private String receive(int uid, JsonObject in) {
        int i = in.get("i").getAsInt(), n = in.get("n").getAsInt();
        if (n < 1 || n > MAX_SOURCE / CHUNK + 1 || i < 0 || i >= n) return null;
        String s = in.get("s").getAsString();
        if (s.length() > CHUNK) return null;
        String[] parts = uploads.compute(uid, (k, v) -> (v == null || v.length != n || i == 0) ? new String[n] : v);
        parts[i] = s;
        for (String p : parts) if (p == null) return null;
        uploads.remove(uid);
        return String.join("", parts);
    }

    // --- vérifier ---------------------------------------------------------------------------------
    private void checkSource(User u, Room room, String source, boolean verbose) {
        Ast.Program prog;
        try {
            prog = compile(source);
        } catch (ScriptError e) {
            sendLog(u, "err", "syntaxe, " + e);
            JsonObject r = new JsonObject();
            r.addProperty("t", "saved");
            r.addProperty("ok", false);
            r.addProperty("line", e.line);
            r.addProperty("msg", e.getMessage());
            send(u, r);
            return;
        }
        List<Checker.Diag> diags = Checker.check(prog, tagCounts(room).keySet(), media.libraryKeys(),
                policy.rankAllows(policy.owner(room.getOwnerId()).rank(), Policy.MEDIA_PERMISSION));
        if (diags.isEmpty()) {
            if (verbose) sendLog(u, "ok", "vérification : aucun problème trouvé (" + prog.handlers().size() + " gestionnaires, "
                    + prog.funcs().size() + " fonctions, " + prog.tests().size() + " tests)");
            return;
        }
        int n = 0;
        for (Checker.Diag d : diags) {
            if (++n > 30) {
                sendLog(u, "warn", "… et " + (diags.size() - 30) + " autres remarques");
                break;
            }
            sendLog(u, d.error() ? "err" : "warn", (d.error() ? "erreur " : "attention ") + d);
        }
    }

    private void sendLog(User u, String lvl, String msg) {
        JsonObject o = logMsg(lvl, msg);
        boolean ok = PluginChannel.send(u, CHANNEL, o.toString());
        LOGGER.debug("RoomScript → {} [{}] envoyé={} : {}", u.getUserInfo().getUsername(), lvl, ok,
                msg.length() > 80 ? msg.substring(0, 80) + "…" : msg);
    }

    // --- tester : les blocs « test » tournent sans toucher à la room ------------------------------
    private void runTests(User u, Room room, String source) {
        Ast.Program prog;
        try {
            prog = compile(source);
        } catch (ScriptError e) {
            sendLog(u, "err", "syntaxe, " + e);
            return;
        }
        if (prog.tests().isEmpty()) {
            sendLog(u, "warn", "aucun test : ajoute par exemple\ntest \"mon test\"\n  verifier 1 + 1 = 2, \"le calcul\"\nfin");
            return;
        }
        Map<String, List<Furni>> tagMap = new java.util.HashMap<>();
        for (String t : tagCounts(room).keySet()) tagMap.put(t, taggedFurni(room, t));
        Map<Integer, Object[]> furni = new java.util.HashMap<>();
        Map<Integer, Integer> states = new java.util.HashMap<>();
        for (UserItem it : room.getFloorItems()) {
            furni.put(it.getId(), new Object[] {(int) it.getX(), (int) it.getY(), it.getZ(), it.getRotation(), it.getBaseItem().getName()});
            try {
                states.put(it.getId(), Integer.parseInt(it.getExtradata().trim()));
            } catch (Exception ignored) {
            }
        }
        Values.Player me = Engine.player(u);
        if (prog.tests().size() > 50) {
            sendLog(u, "warn", "50 tests au plus : les suivants ne sont pas lancés");
        }
        if (!testing.add(u.getUserInfo().getId())) {
            sendLog(u, "warn", "des tests tournent déjà : attends qu'ils finissent");
            return;
        }
        Thread.ofVirtual().name("roomscript-test").start(() -> {
          try {
            int ok = 0;
            long debut = System.currentTimeMillis();
            List<Ast.Test> liste = prog.tests().subList(0, Math.min(50, prog.tests().size()));
            for (Ast.Test t : liste) {
                if (System.currentTimeMillis() - debut > 10_000) {
                    sendLog(u, "warn", "les tests ont pris plus de 10 secondes en tout : arrêtés");
                    break;
                }
                Engine e = new Engine(this, null, prog);
                e.testTags = tagMap;
                e.testFurni.putAll(furni);
                e.testStates.putAll(states);
                e.testPlayer = me;
                Engine.Ctx c = new Engine.Ctx();
                c.locals.put("moi", me);
                String error = null;
                java.util.concurrent.ScheduledFuture<?> guard = scheduler.schedule(e::halt, 3, TimeUnit.SECONDS);
                try {
                    e.exec(prog.init(), c);
                    c.steps = 0;
                    e.exec(t.body(), c);
                } catch (ScriptError err) {
                    error = err.toString();
                } catch (Engine.StopSignal | Engine.ReturnSignal | Engine.BreakSignal stop) {
                    if (!e.isRunning()) error = "trop long (plus de 3 secondes) : boucle sans fin ?";
                } catch (Throwable th) {
                    error = "erreur interne : " + th;
                } finally {
                    guard.cancel(false);
                }
                for (String line : e.testOut) {
                    if (line.startsWith("log ")) sendLog(u, "log", "  [" + t.name() + "] " + line.substring(4));
                }
                if (error == null && e.testFailures.isEmpty()) {
                    ok++;
                    sendLog(u, "ok", "✔ test « " + t.name() + " » (" + e.testChecks + " vérification" + (e.testChecks > 1 ? "s" : "") + ")");
                } else {
                    sendLog(u, "err", "✖ test « " + t.name() + " »" + (error != null ? " : " + error : ""));
                    int k = 0;
                    for (String f : e.testFailures) {
                        if (++k > 5) break;
                        sendLog(u, "err", "    " + f);
                    }
                }
            }
            sendLog(u, ok == liste.size() ? "ok" : "warn", ok + "/" + liste.size() + " tests réussis");
          } finally {
            testing.remove(u.getUserInfo().getId());
          }
        });
    }

    // --- copier pour l'IA : tout ce qu'une IA doit savoir de la room, en un texte --------------------
    private static String reference() {
        try (java.io.InputStream in = RoomScriptPlugin.class.getResourceAsStream("/IA.md")) {
            return in == null ? "(référence absente)" : new String(in.readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        } catch (Exception e) {
            return "(référence illisible)";
        }
    }

    String exportForAi(Room room) {
        StringBuilder sb = new StringBuilder();
        sb.append("# Contexte RoomScript : room « ").append(room.getName()).append(" » (n°").append(room.getId()).append(")\n\n");
        sb.append("Tu aides à programmer un jeu dans un hôtel Habbo avec le langage RoomScript (référence complète à la fin).\n");
        sb.append("Réponds avec le SCRIPT COMPLET dans un seul bloc de code (le joueur le colle dans l'éditeur à la place de l'ancien).\n");
        sb.append("Si la forme de la room doit changer, donne aussi un PLAN (voir « Plan de la room ») à coller dans l'éditeur de plan.\n");
        sb.append("Ajoute des blocs « test » pour vérifier ta logique : le joueur les lance avec le bouton Tester.\n");
        sb.append(policy.describe(policy.owner(room.getOwnerId()))).append("\n\n");

        // plan
        polaris.hotel.rooms.RoomLayout layout = room.getLayout();
        sb.append("## Plan de la room\n");
        sb.append("Une ligne par rangée y (de 0 en haut), un caractère par colonne x (de 0 à gauche). ");
        sb.append("x = vide, 0-9 puis a-z = hauteur. Porte : (").append(layout.getDoorX()).append(", ").append(layout.getDoorY())
                .append("). À l'écran, +x va vers le bas-droite et +y vers le bas-gauche.\n```\n");
        sb.append(layout.getHeightmap().replace("\r\n", "\n").replace("\r", "\n").trim()).append("\n```\n\n");

        // tags
        Map<String, Set<Integer>> tg = roomTags(room.getId());
        Map<Integer, List<String>> tagsOf = new java.util.HashMap<>();
        for (Map.Entry<String, Set<Integer>> en : tg.entrySet())
            for (int id : en.getValue()) tagsOf.computeIfAbsent(id, k -> new ArrayList<>()).add("#" + en.getKey());
        Map<String, Integer> counts = tagCounts(room);
        sb.append("## Tags (furnis nommés, utilisables comme #nom dans le script, listés par id croissant)\n");
        if (counts.isEmpty()) sb.append("(aucun : « :tag nom » puis double-clic sur des furnis pour en créer)\n");
        counts.forEach((k, v) -> sb.append("- #").append(k).append(" : ").append(v).append(" furni(s)\n"));
        sb.append('\n');

        // furnis
        List<UserItem> items = new ArrayList<>(room.getFloorItems());
        items.sort((x, y) -> x.getY() != y.getY() ? Integer.compare(x.getY(), y.getY()) : Integer.compare(x.getX(), y.getX()));
        // une ligne par type : ce qu'on peut faire avec (états, taille, interaction)
        Map<String, UserItem> types = new TreeMap<>();
        Map<String, Integer> typeCount = new HashMap<>();
        for (UserItem it : items) {
            types.putIfAbsent(it.getBaseItem().getName(), it);
            typeCount.merge(it.getBaseItem().getName(), 1, Integer::sum);
        }
        sb.append("## Types de furnis présents (nom technique à utiliser dans poser / remplir / \"type\")\n");
        for (Map.Entry<String, UserItem> en : types.entrySet()) {
            polaris.hotel.items.Item base = en.getValue().getBaseItem();
            String inter = base.getInteractionType() == null ? "default" : base.getInteractionType().getName();
            sb.append("- ").append(en.getKey()).append(" ×").append(typeCount.get(en.getKey())).append(" : ")
                    .append(base.getWidth()).append("x").append(base.getLength()).append(", ")
                    .append(Math.max(1, base.getStateCount())).append(" état(s), interaction ").append(inter)
                    .append(base.allowWalk() ? ", on marche dessus" : ", bloque le passage").append('\n');
        }
        sb.append('\n');
        sb.append("## Furnis au sol (").append(items.size()).append(") : type (x, y) z rot état [tags]\n");
        int shown = 0;
        for (UserItem it : items) {
            if (++shown > 800) {
                sb.append("… (").append(items.size() - 800).append(" de plus)\n");
                break;
            }
            sb.append(it.getBaseItem().getName()).append(" (").append(it.getX()).append(", ").append(it.getY()).append(") ")
                    .append(Engine.fmt(it.getZ())).append(" r").append(it.getRotation()).append(" e").append(it.getExtradata());
            List<String> t = tagsOf.get(it.getId());
            if (t != null) sb.append(' ').append(String.join(" ", t));
            if (it.isTemporary()) sb.append(" (posé par le script)");
            sb.append('\n');
        }
        sb.append('\n');

        // script, console, bibliothèques
        sb.append("## Script actuel\n```\n").append(loadScript(room.getId()).source()).append("\n```\n\n");
        sb.append("## Console de l'éditeur (dernières lignes)\n```\n");
        Deque<String[]> d = logs.get(room.getId());
        if (d != null) synchronized (d) {
            for (String[] l : d) sb.append(l[0]).append(" : ").append(l[1]).append('\n');
        }
        sb.append("```\n\n## Bibliothèques publiées (importer \"nom\")\n").append(libList()).append('\n');
        sb.append("## Images et sons de la bibliothèque (à utiliser tels quels : \"img:nom\", \"son:nom\")\n");
        List<Media.Meta> lib = media.library();
        if (lib.isEmpty()) sb.append("(aucun : un staff en ajoute avec « :script image nom https://… » ou « :script son nom https://… »)\n");
        for (Media.Meta m : lib) sb.append("- ").append(m.key()).append(" (").append(m.mime()).append(")\n");
        boolean urls = policy.rankAllows(policy.owner(room.getOwnerId()).rank(), Policy.MEDIA_PERMISSION);
        sb.append(urls ? "Le propriétaire peut aussi utiliser des images et sons par adresse (\"https://…\").\n"
                : "Le propriétaire ne peut PAS utiliser d'adresses https:// : seulement la bibliothèque ci-dessus (ou des emoji).\n");
        sb.append('\n');
        sb.append(reference());
        return sb.toString();
    }

    private void sendExport(User u, Room room) {
        String text = exportForAi(room);
        int n = Math.max(1, (text.length() + CHUNK - 1) / CHUNK);
        for (int i = 0; i < n; i++) {
            JsonObject o = new JsonObject();
            o.addProperty("t", "export");
            o.addProperty("i", i);
            o.addProperty("n", n);
            o.addProperty("s", text.substring(i * CHUNK, Math.min(text.length(), (i + 1) * CHUNK)));
            send(u, o);
        }
    }

    private void send(User u, JsonObject o) {
        PluginChannel.send(u, CHANNEL, o.toString());
    }

    private JsonObject roomMsg(Room room, boolean canEdit) {
        JsonObject o = new JsonObject();
        o.addProperty("t", "room");
        o.addProperty("id", room.getId());
        o.addProperty("name", room.getName());
        o.addProperty("canEdit", canEdit);
        return o;
    }

    /** L'éditeur ouvert d'un joueur qui vient d'entrer dans une room. */
    private void refreshEditor(User u, Room room) {
        if (room.getUser(u.getUserInfo().getId()) == null) return;
        for (Set<Integer> s : editors.values()) s.remove(u.getUserInfo().getId());
        tagMode.remove(u.getUserInfo().getId());
        if (!canEdit(u, room)) {
            send(u, roomMsg(room, false));
            return;
        }
        editors.computeIfAbsent(room.getId(), k -> ConcurrentHashMap.newKeySet()).add(u.getUserInfo().getId());
        sendAll(u, room);
    }

    /** Le script (en morceaux), l'état et le journal, pour un éditeur qui s'ouvre. */
    private void sendAll(User u, Room room) {
        send(u, roomMsg(room, true));
        String src = loadScript(room.getId()).source();
        int n = Math.max(1, (src.length() + CHUNK - 1) / CHUNK);
        for (int i = 0; i < n; i++) {
            JsonObject o = new JsonObject();
            o.addProperty("t", "src");
            o.addProperty("i", i);
            o.addProperty("n", n);
            o.addProperty("s", src.substring(Math.min(src.length(), i * CHUNK), Math.min(src.length(), (i + 1) * CHUNK)));
            send(u, o);
        }
        Deque<String[]> d = logs.get(room.getId());
        if (d != null) {
            synchronized (d) {
                for (String[] l : d) send(u, logMsg(l[0], l[1]));
            }
        }
        sendState(room, u);
    }

    private JsonObject stateMsg(Room room, User u) {
        JsonObject o = new JsonObject();
        o.addProperty("t", "state");
        Engine e = engines.get(room.getId());
        o.addProperty("running", e != null && e.isRunning());
        JsonObject t = new JsonObject();
        tagCounts(room).forEach(t::addProperty);
        o.add("tags", t);
        String mode = tagMode.get(u.getUserInfo().getId());
        o.addProperty("tagmode", mode == null ? "" : mode);
        return o;
    }

    private void sendState(Room room, User u) {
        send(u, stateMsg(room, u));
    }

    private void sendState(Room room) {
        Set<Integer> s = editors.get(room.getId());
        if (s == null) return;
        for (int id : s) {
            User u = room.getUser(id);
            if (u != null) sendState(room, u);
        }
    }

    private static JsonObject logMsg(String lvl, String msg) {
        JsonObject o = new JsonObject();
        o.addProperty("t", "log");
        o.addProperty("lvl", lvl);
        o.addProperty("msg", msg.length() > 1000 ? msg.substring(0, 1000) : msg);
        return o;
    }

    /** Une ligne dans la console de l'éditeur (gardée pour ceux qui l'ouvriront ensuite). */
    private final ConcurrentHashMap<Integer, Long> lastErrLog = new ConcurrentHashMap<>();

    void log(int roomId, String lvl, String msg) {
        if (msg.length() > 1000) msg = msg.substring(0, 1000) + "…";
        if (lvl.equals("err") || lvl.equals("warn")) {
            // aussi dans le journal de l'émulateur, pour les admins (une ligne toutes les 5 s par room au plus)
            long now = System.currentTimeMillis();
            Long last = lastErrLog.get(roomId);
            if (last == null || now - last > 5000) {
                lastErrLog.put(roomId, now);
                LOGGER.info("RoomScript room {} [{}] {}", roomId, lvl, msg.length() > 300 ? msg.substring(0, 300) + "…" : msg);
            }
        }
        Deque<String[]> d = logs.computeIfAbsent(roomId, k -> new ArrayDeque<>());
        synchronized (d) {
            d.addLast(new String[] {lvl, msg});
            while (d.size() > 80) d.removeFirst();
        }
        Set<Integer> s = editors.get(roomId);
        if (s == null || s.isEmpty()) return;
        Room room = Emulator.getGameEnvironment().getRoomManager().getRoom(roomId);
        if (room == null) return;
        JsonObject o = logMsg(lvl, msg);
        for (int id : s) {
            User u = room.getUser(id);
            if (u != null) send(u, o);
        }
    }

    // --- barres de vie et bandeau (pour tous les joueurs de la room) ---------------------------
    private JsonObject overlayMsg(Engine e) {
        JsonObject o = new JsonObject();
        o.addProperty("t", "overlay");
        o.addProperty("room", e.roomId);
        o.addProperty("hud", e.hud);
        o.addProperty("keys", e.isRunning() && e.wantsKeys());
        com.google.gson.JsonArray arr = new com.google.gson.JsonArray();
        for (Engine.Bar b : e.bars.values()) {
            JsonObject j = new JsonObject();
            j.addProperty("c", b.cat());
            j.addProperty("id", b.id());
            j.addProperty("v", b.v());
            j.addProperty("m", b.m());
            j.addProperty("l", b.label());
            j.addProperty("k", b.kind());
            if (!b.color().isEmpty()) j.addProperty("col", b.color());
            arr.add(j);
            if (arr.size() >= 200) break;
        }
        o.add("bars", arr);
        JsonObject veil = e.roomVeil, music = e.roomMusic, weather = e.roomWeather;
        if (veil != null) o.add("veil", veil);
        if (music != null) o.add("music", music);
        if (weather != null) o.add("weather", weather);
        JsonObject dark = e.roomDark;
        if (dark != null) {
            o.add("dark", dark);
            com.google.gson.JsonArray ls = new com.google.gson.JsonArray();
            for (JsonObject l : e.lights.values()) ls.add(l);
            o.add("lights", ls);
        }
        JsonObject e3 = e.screen3d;
        if (e3 != null) o.add("e3", e3);
        return o;
    }

    /** Un projectile animé chez tous les joueurs de la room (de / vers : « catégorie:id »). */
    void broadcastFx(Engine e, String from, String to, String color, int size, boolean boom) {
        JsonObject o = new JsonObject();
        o.addProperty("t", "fx");
        o.addProperty("room", e.roomId);
        o.addProperty("a", from);
        o.addProperty("b", to);
        o.addProperty("col", color);
        o.addProperty("size", size);
        o.addProperty("boom", boom);
        for (User u : e.room.getCurrentUsers().values()) send(u, o);
    }

    /** Une fenêtre de choix pour un joueur ; sa réponse revient en « menu » sur le canal. */
    void sendMenu(User u, String id, String title, List<String> options) {
        JsonObject o = new JsonObject();
        o.addProperty("t", "menu");
        o.addProperty("id", id);
        o.addProperty("title", title);
        com.google.gson.JsonArray arr = new com.google.gson.JsonArray();
        for (String s : options.subList(0, Math.min(options.size(), 10))) arr.add(s);
        o.add("options", arr);
        send(u, o);
    }

    void broadcastOverlay(Engine e) {
        JsonObject o = overlayMsg(e);
        for (User u : e.room.getCurrentUsers().values()) send(u, o);
    }

    private void sendOverlay(User u, Engine e) {
        send(u, overlayMsg(e));
    }

    // --- panneaux, effets, images et sons ------------------------------------------------------------
    void sendRaw(User u, String payload) {
        PluginChannel.send(u, CHANNEL, payload);
    }

    void broadcastRaw(Engine e, JsonObject o) {
        String p = o.toString();
        for (User u : e.room.getCurrentUsers().values()) PluginChannel.send(u, CHANNEL, p);
    }

    /** Le script s'arrête : ses panneaux, voiles, sons et bannières disparaissent chez tout le monde. */
    void broadcastReset(Engine e) {
        if (e.room == null) return;
        JsonObject o = new JsonObject();
        o.addProperty("t", "reset");
        o.addProperty("room", e.roomId);
        broadcastRaw(e, o);
    }

    private static final java.util.regex.Pattern MEDIA_KEY = java.util.regex.Pattern.compile("(img|son):[a-z0-9_]{1,32}|url(img|son):[0-9a-f]{40}");
    private static final long MEDIA_BYTES_PER_MIN = 24L * 1024 * 1024;
    private static final int MEDIA_PART = 15_000;
    private final ConcurrentHashMap<Integer, long[]> mediaBudget = new ConcurrentHashMap<>();

    private void onMediaRequest(User u, Room room, JsonObject in) {
        List<String> keys = new ArrayList<>();
        try {
            if (in.get("k").isJsonArray()) for (var k : in.getAsJsonArray("k")) keys.add(k.getAsString());
            else keys.add(in.get("k").getAsString());
        } catch (Exception ex) {
            return;
        }
        Engine e = engines.get(room.getId());
        int n = 0;
        for (String key : keys) {
            if (++n > 20) break;
            if (key == null || !MEDIA_KEY.matcher(key).matches()) continue;
            boolean lib = key.startsWith("img:") || key.startsWith("son:");
            if (!lib && (e == null || !e.mediaKeys.contains(key))) {
                mediaError(u, key, "non autorisé");
                continue;
            }
            String kind = lib ? key.substring(0, 3) : key.substring(3, 6);
            java.util.concurrent.CompletableFuture<Media.Meta> f = lib
                    ? (media.meta(key) != null ? java.util.concurrent.CompletableFuture.completedFuture(media.meta(key))
                            : java.util.concurrent.CompletableFuture.failedFuture(new IllegalStateException("introuvable dans la bibliothèque")))
                    : media.ensure(key, kind, media.urlOf(key));
            f.thenCompose(m -> media.data(m).thenApply(d -> new Object[] {m, d})).whenComplete((r, err) -> {
                if (err != null) {
                    mediaError(u, key, Media.cause(err));
                    return;
                }
                Media.Meta m = (Media.Meta) r[0];
                byte[] d = (byte[]) r[1];
                long now = System.currentTimeMillis();
                long[] b = mediaBudget.computeIfAbsent(u.getUserInfo().getId(), k -> new long[2]);
                synchronized (b) {
                    if (now - b[0] > 60_000) {
                        b[0] = now;
                        b[1] = 0;
                    }
                    if (b[1] + d.length > MEDIA_BYTES_PER_MIN) {
                        mediaError(u, key, "trop de médias demandés : réessaie dans une minute");
                        return;
                    }
                    b[1] += d.length;
                }
                streamMedia(u, key, m, d);
            });
        }
    }

    private void mediaError(User u, String key, String why) {
        JsonObject o = new JsonObject();
        o.addProperty("t", "media");
        o.addProperty("k", key);
        o.addProperty("err", why == null ? "indisponible" : (why.length() > 200 ? why.substring(0, 200) : why));
        send(u, o);
    }

    /** Envoie un média en morceaux, quelques-uns toutes les 40 ms pour ne pas encombrer la connexion du joueur. */
    private void streamMedia(User u, String key, Media.Meta m, byte[] d) {
        String b64 = java.util.Base64.getEncoder().encodeToString(d);
        int n = Math.max(1, (b64.length() + MEDIA_PART - 1) / MEDIA_PART);
        java.util.concurrent.atomic.AtomicInteger next = new java.util.concurrent.atomic.AtomicInteger();
        Runnable[] task = new Runnable[1];
        task[0] = () -> {
            for (int k = 0; k < 6; k++) {
                int i = next.getAndIncrement();
                if (i >= n) return;
                JsonObject o = new JsonObject();
                o.addProperty("t", "media");
                o.addProperty("k", key);
                o.addProperty("h", m.hash());
                o.addProperty("mime", m.mime());
                o.addProperty("i", i);
                o.addProperty("n", n);
                o.addProperty("s", b64.substring(i * MEDIA_PART, Math.min(b64.length(), (i + 1) * MEDIA_PART)));
                if (!PluginChannel.send(u, CHANNEL, o.toString())) return; // parti
            }
            try {
                scheduler.schedule(task[0], 40, TimeUnit.MILLISECONDS);
            } catch (Exception ignored) {
            }
        };
        task[0].run();
    }

    private boolean mediaStaff(User u) {
        Rank r = u.getUserInfo().getRank();
        return policy.rankAllows(r == null ? 1 : r.getId(), Policy.MEDIA_PERMISSION);
    }

    /** :script media · :script media supprimer img:nom · :script image nom https://… · :script son nom https://… */
    private void mediaCommand(User u, String arg) {
        String[] w = arg.trim().split("\\s+");
        String sub = Lexer.fold(w[0].toLowerCase());
        if (sub.startsWith("media")) {
            if (w.length >= 3 && Lexer.fold(w[1].toLowerCase()).matches("supprimer|suppr|retirer")) {
                if (!mediaStaff(u)) {
                    tell(u, "Il faut la permission " + Policy.MEDIA_PERMISSION + " pour gérer les images et les sons.");
                    return;
                }
                String key = w[2].toLowerCase();
                tell(u, media.remove(key) ? "« " + key + " » retiré de la bibliothèque." : "« " + key + " » n'existe pas (écris img:nom ou son:nom).");
                return;
            }
            List<Media.Meta> lib = media.library();
            if (lib.isEmpty()) {
                tell(u, "Bibliothèque vide. Un staff ajoute : « :script image nom https://… » ou « :script son nom https://… ».");
                return;
            }
            StringBuilder img = new StringBuilder(), snd = new StringBuilder();
            for (Media.Meta m : lib) (m.kind().equals("img") ? img : snd).append(m.key()).append("  ");
            if (img.length() > 0) for (String part : wrap("Images : " + img.toString().trim())) tell(u, part);
            if (snd.length() > 0) for (String part : wrap("Sons : " + snd.toString().trim())) tell(u, part);
            return;
        }
        String kind = sub.equals("image") ? "img" : "son";
        if (w.length < 3) {
            tell(u, "Usage : « :script " + sub + " nom https://… » (nom : lettres, chiffres et _). Puis dans un script : \"" + kind + ":nom\".");
            return;
        }
        if (!mediaStaff(u)) {
            tell(u, "Il faut la permission " + Policy.MEDIA_PERMISSION + " pour ajouter des images et des sons.");
            return;
        }
        String name = Lexer.fold(w[1].toLowerCase()).replace("img:", "").replace("son:", "");
        if (!Media.NAME.matcher(name).matches()) {
            tell(u, "Nom invalide : lettres minuscules, chiffres et _ (32 au plus).");
            return;
        }
        String url = w[2];
        String why = Media.checkUrl(url);
        if (why != null) {
            tell(u, "Adresse refusée : " + why);
            return;
        }
        tell(u, "Téléchargement de " + kind + ":" + name + "…");
        media.addNamed(kind, name, url, u.getUserInfo().getId(), u.getUserInfo().getUsername()).whenComplete((m, err) -> {
            if (err != null) tell(u, "✖ " + kind + ":" + name + " : " + Media.cause(err));
            else tell(u, "✔ " + m.key() + " ajouté (" + m.mime() + ", " + Math.max(1, m.size() / 1024) + " ko). Dans un script : \"" + m.key() + "\"");
        });
    }

    private static List<String> wrap(String s) {
        List<String> out = new ArrayList<>();
        while (s.length() > 380) {
            int cut = s.lastIndexOf("  ", 380);
            if (cut < 50) cut = 380;
            out.add(s.substring(0, cut));
            s = s.substring(cut).trim();
        }
        out.add(s);
        return out;
    }

    /** Fait parler un joueur à voix haute (commande « parler »). */
    void say(Room room, User u, String msg) {
        room.talk(u, new RoomChatMessage(msg, u, RoomChatMessageBubbles.NORMAL), RoomChatType.TALK, true);
    }
}
