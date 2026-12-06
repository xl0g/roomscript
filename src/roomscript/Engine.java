package roomscript;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Objects;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ScheduledFuture;
import java.util.concurrent.ThreadLocalRandom;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;
import polaris.hotel.bots.Bot;
import polaris.hotel.items.interactions.wired.effects.WiredEffectTeleport;
import polaris.hotel.rooms.Room;
import polaris.hotel.rooms.RoomChatMessage;
import polaris.hotel.rooms.RoomChatMessageBubbles;
import polaris.hotel.rooms.RoomTile;
import polaris.hotel.rooms.RoomUnit;
import polaris.hotel.rooms.RoomUnitType;
import polaris.hotel.rooms.RoomUserRotation;
import polaris.hotel.users.User;
import polaris.hotel.users.UserGender;
import polaris.hotel.users.UserItem;
import polaris.hotel.wired.core.WiredFreezeUtil;
import polaris.messages.outgoing.rooms.users.RoomUserStatusComposer;
import polaris.messages.outgoing.rooms.users.RoomUserWhisperComposer;
import polaris.messages.outgoing.rooms.users.RoomUsersComposer;
import roomscript.Ast.*;
import roomscript.Values.Furni;
import roomscript.Values.Npc;
import roomscript.Values.Dict;
import roomscript.Values.Player;
import roomscript.Values.Sprite;
import roomscript.Values.Tile;
import roomscript.Values.Zone;

/** Le script d'une room en marche : ses variables, ses minuteries et ses gestionnaires en cours. */
final class Engine {
    static final int MAX_STEPS = 200_000;
    static final int MAX_TASKS = 300;
    static final int MAX_DEPTH = 64;
    static final int MAX_MSGS_PER_SEC = 40;
    static final int MAX_LIST = 10_000;
    /** la plus longue chaîne de caractères qu'un script peut fabriquer */
    static final int MAX_TEXT = 100_000;
    /** la plus courte pause d'« attendre » (secondes) */
    static final double MIN_WAIT = 0.05;
    static final int MAX_BOTS = 60;
    private static final java.util.concurrent.atomic.AtomicInteger NEXT_BOT_ID =
            new java.util.concurrent.atomic.AtomicInteger(1_900_000_000);
    private static final Object NIL = new Object();

    final int roomId;
    final Room room;
    private final Program prog;
    private final RoomScriptPlugin plugin;
    private final ConcurrentHashMap<String, Object> globals = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<Integer, ConcurrentHashMap<String, Object>> playerVars = new ConcurrentHashMap<>();
    private final Set<Thread> threads = ConcurrentHashMap.newKeySet();
    private final List<ScheduledFuture<?>> timers = new ArrayList<>();
    final Set<Integer> present = ConcurrentHashMap.newKeySet();
    /** Les bots créés par le script : supprimés quand il s'arrête. */
    private final ConcurrentHashMap<Integer, Bot> bots = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<Integer, ConcurrentHashMap<String, Object>> botVars = new ConcurrentHashMap<>();
    /** Les furnis temporaires posés par le script (poser) : enlevés quand il s'arrête. */
    private final ConcurrentHashMap<Integer, UserItem> placed = new ConcurrentHashMap<>();

    /** Une barre de vie au-dessus d'un objet de la room (catégorie 10 furni, 100 avatar / bot). */
    record Bar(String kind, int cat, int id, double v, double m, String label, String color) {}

    final ConcurrentHashMap<String, Bar> bars = new ConcurrentHashMap<>();

    // Mode test (sans room, voir test/RunTest.java) : les tags sont fournis, les états et messages sont affichés.
    Map<String, List<Furni>> testTags = new HashMap<>();
    final Map<Integer, Integer> testStates = new ConcurrentHashMap<>();
    final List<String> testOut = Collections.synchronizedList(new ArrayList<>());
    /** Mode test : les vérifications qui ont échoué (« ligne N : message »). */
    final List<String> testFailures = Collections.synchronizedList(new ArrayList<>());
    int testChecks;
    /** Mode test : position et type des furnis de la vraie room (id → [x, y, z, rot, type]). */
    final Map<Integer, Object[]> testFurni = new HashMap<>();
    boolean testEcho;
    Player testPlayer;
    static final int MAX_PLACED = 1000;
    volatile String hud = "";
    /** Le voile et la musique de toute la room (envoyés aussi aux joueurs qui arrivent) ; null : aucun. */
    volatile JsonObject roomVeil, roomMusic;
    /** Les images et sons par adresse que ce script affiche : seuls ceux-là peuvent être demandés par les joueurs. */
    final Set<String> mediaKeys = ConcurrentHashMap.newKeySet();
    static final Set<String> UI_COMMANDS = Set.of("panneau", "voile", "flash", "secouer", "banniere", "son", "musique",
            "particules", "meteo", "obscurite", "lumiere");
    static final Set<String> PARTICULES = Set.of("explosion", "etincelles", "fumee", "feu", "confettis", "coeurs", "bulles",
            "etoiles", "magie", "eclaboussures");
    static final Set<String> METEOS = Set.of("neige", "pluie", "feuilles", "petales");
    /** La météo de toute la room (envoyée aussi à ceux qui arrivent) ; null : aucune. */
    volatile JsonObject roomWeather;
    /** L'obscurité de la room et les lumières qui la percent (gardées pour ceux qui arrivent). */
    volatile JsonObject roomDark;
    final ConcurrentHashMap<String, JsonObject> lights = new ConcurrentHashMap<>();
    static final int MAX_LUMIERES = 120;
    private final AtomicBoolean overlayDirty = new AtomicBoolean();
    private final AtomicInteger tasks = new AtomicInteger();
    private volatile boolean running = true;
    /** Les droits du propriétaire de la room (null : mode test, aucune limite). */
    Policy.Owner owner;
    private long rateWindow;
    private int rateCount;
    private volatile long lastOverloadLog;

    static final class Ctx {
        final HashMap<String, Object> locals = new HashMap<>();
        int steps;
        int depth;
        boolean noWait;
    }

    static final class StopSignal extends RuntimeException {
        StopSignal() {
            super(null, null, false, false);
        }
    }

    static final class BreakSignal extends RuntimeException {
        BreakSignal() {
            super(null, null, false, false);
        }
    }

    static final class ReturnSignal extends RuntimeException {
        final Object value;

        ReturnSignal(Object value) {
            super(null, null, false, false);
            this.value = value;
        }
    }

    interface Matcher {
        Object match(Handler h, Ctx c);
    }

    Engine(RoomScriptPlugin plugin, Room room, Program prog) {
        this.plugin = plugin;
        this.room = room;
        this.roomId = room == null ? 0 : room.getId();
        this.prog = prog;
    }

    /** Arrête un test trop long (mode test). */
    void halt() {
        running = false;
    }

    boolean isRunning() {
        return running;
    }

    // --- cycle de vie -------------------------------------------------------------------------
    void start() {
        for (User u : room.getCurrentUsers().values()) present.add(u.getUserInfo().getId());
        // Le code d'initialisation est du code du script : il tourne dans son propre fil, pas sur le thread de
        // l'émulateur qui charge la room ou enregistre le script (on l'attend au plus 3 s).
        Thread t = Thread.ofVirtual().name("roomscript-init-" + roomId).start(() -> {
            try {
                Ctx init = new Ctx();
                init.noWait = true;
                try {
                    exec(prog.init(), init);
                } catch (ScriptError e) {
                    plugin.log(roomId, "err", e.toString());
                } catch (StopSignal | BreakSignal | ReturnSignal ignored) {
                }
                for (Handler h : prog.handlers()) {
                    if (h.kind() == Kind.TIMER) {
                        double sec;
                        try {
                            sec = num(eval(h.arg(), new Ctx()), h.line()) * h.factor();
                        } catch (ScriptError e) {
                            plugin.log(roomId, "err", e.toString());
                            continue;
                        }
                        if (sec < 0.5) {
                            plugin.log(roomId, "warn", "ligne " + h.line() + " : intervalle minimum 0,5 s (corrigé)");
                            sec = 0.5;
                        }
                        long ms = (long) (sec * 1000);
                        AtomicBoolean busy = new AtomicBoolean();
                        timers.add(plugin.scheduler().scheduleAtFixedRate(() -> {
                            if (!running || !busy.compareAndSet(false, true)) return;
                            boolean started = spawn(() -> {
                                try {
                                    exec(h.body(), new Ctx());
                                } finally {
                                    busy.set(false);
                                }
                            });
                            if (!started) busy.set(false);
                        }, ms, ms, TimeUnit.MILLISECONDS));
                    } else if (h.kind() == Kind.DEMARRAGE) {
                        spawn(() -> exec(h.body(), new Ctx()));
                    }
                }
                plugin.broadcastOverlay(this); // les joueurs déjà là apprennent si le script écoute le clavier
            } catch (Throwable e) {
                if (!(e instanceof StopSignal)) plugin.log(roomId, "err", "démarrage : " + (e instanceof ScriptError ? e.toString() : "erreur interne " + e));
            } finally {
                threads.remove(Thread.currentThread());
            }
        });
        threads.add(t);
        try {
            t.join(3000);
        } catch (InterruptedException ignored) {
            Thread.currentThread().interrupt();
        }
    }

    void stop() {
        running = false;
        for (ScheduledFuture<?> f : timers) f.cancel(false);
        timers.clear();
        for (Thread t : threads) t.interrupt();
        for (Bot b : bots.values()) removeBot(b);
        bots.clear();
        removePlaced(new ArrayList<>(placed.values()));
        placed.clear();
        bars.clear();
        hud = "";
        roomVeil = null;
        roomMusic = null;
        roomWeather = null;
        roomDark = null;
        lights.clear();
        sprites.clear();
        spriteVars.clear();
        spriteSent.clear();
        restoreCostumes();
        fresques.clear();
        choixOuverts.clear();
        fresquesVues.clear();
        plugin.broadcastOverlay(this);
        try {
            plugin.scheduler().execute(() -> plugin.store().flush(roomId));
        } catch (RuntimeException ignored) {
        }
        plugin.broadcastReset(this); // panneaux, voiles, sons et bannières de ce script disparaissent chez tout le monde
    }

    /** Lance un gestionnaire dans son propre fil (virtuel) ; false s'il y en a déjà trop. */
    private boolean spawn(Runnable body) {
        if (!running) return false;
        if (tasks.incrementAndGet() > MAX_TASKS) {
            tasks.decrementAndGet();
            long now = System.currentTimeMillis();
            if (now - lastOverloadLog > 5000) {
                lastOverloadLog = now;
                plugin.log(roomId, "warn", "trop de gestionnaires en cours (" + MAX_TASKS + ") : des événements sont ignorés");
            }
            return false;
        }
        Thread t = Thread.ofVirtual().name("roomscript-" + roomId).unstarted(() -> {
            try {
                body.run();
            } catch (StopSignal | BreakSignal | ReturnSignal ignored) {
            } catch (ScriptError e) {
                plugin.log(roomId, "err", e.toString());
            } catch (Throwable e) {
                plugin.log(roomId, "err", "erreur interne : " + e);
            } finally {
                threads.remove(Thread.currentThread());
                tasks.decrementAndGet();
            }
        });
        threads.add(t);
        t.start();
        return true;
    }

    // --- événements ---------------------------------------------------------------------------
    private void fire(Kind kind, User u, Map<String, Object> binds, Matcher m) {
        if (!running || !hasHandler(kind)) return;
        Object moi = u != null ? player(u) : null;
        // Les filtres (« quand clique sur X », « quand dit "…" ») sont du code du script : ils s'évaluent dans un fil
        // du script, jamais sur le thread de l'émulateur qui a reçu l'événement (paquet, pas, chat).
        spawn(() -> {
            for (Handler h : prog.handlers()) {
                if (h.kind() != kind || !running) continue;
                Ctx c = new Ctx();
                if (moi != null) c.locals.put("moi", moi);
                c.locals.putAll(binds);
                if (m != null) {
                    c.noWait = true;
                    Object match;
                    try {
                        match = m.match(h, c);
                    } catch (ScriptError e) {
                        plugin.log(roomId, "err", e.toString());
                        continue;
                    } catch (RuntimeException e) {
                        continue;
                    }
                    if (match == null) continue;
                    if (match instanceof Furni f) c.locals.put("furni", f);
                    c.noWait = false;
                    c.steps = 0;
                }
                spawn(() -> exec(h.body(), c));
            }
        });
    }

    void onEnter(User u) {
        present.add(u.getUserInfo().getId());
        fire(Kind.ENTRE, u, Map.of(), null);
    }

    void onExit(User u) {
        if (!present.remove(u.getUserInfo().getId())) return;
        fire(Kind.SORT, u, Map.of(), null);
    }

    void onLeaveTile(User u, int fx, int fy, int tx, int ty) {
        if (!hasHandler(Kind.QUITTE)) return;
        Set<Integer> from = idsAt(fx, fy), to = idsAt(tx, ty);
        fire(Kind.QUITTE, u, Map.of(), (h, c) -> {
            Object target = eval(h.arg(), c);
            Object a = keyAt(target, fx, fy, from);
            if (a == null) return null;
            return Objects.equals(a, keyAt(target, tx, ty, to)) ? null : a;
        });
    }

    void onArriveTile(User u, int fx, int fy, int tx, int ty) {
        if (!hasHandler(Kind.MARCHE)) return;
        Set<Integer> from = idsAt(fx, fy), to = idsAt(tx, ty);
        fire(Kind.MARCHE, u, Map.of(), (h, c) -> {
            Object target = eval(h.arg(), c);
            Object a = keyAt(target, tx, ty, to);
            if (a == null) return null;
            return Objects.equals(a, keyAt(target, fx, fy, from)) ? null : a;
        });
    }

    void onClick(User u, UserItem item) {
        if (!hasHandler(Kind.CLIQUE)) return;
        Furni clicked = new Furni(item.getId());
        fire(Kind.CLIQUE, u, Map.of("cible", clicked), (h, c) -> matchesFurni(eval(h.arg(), c), item) ? clicked : null);
    }

    /** Clic sur un avatar ou un bot (par l'id de son unité dans la room). */
    void onClickUnit(User u, int unitId) {
        if (!hasHandler(Kind.CLIQUE)) return;
        Object clicked = null;
        for (Map.Entry<Integer, Bot> en : bots.entrySet()) {
            RoomUnit unit = en.getValue().getRoomUnit();
            if (unit != null && unit.getId() == unitId) clicked = new Npc(en.getKey());
        }
        if (clicked == null) {
            for (User other : room.getCurrentUsers().values()) {
                if (other.getRoomUnit() != null && other.getRoomUnit().getId() == unitId) clicked = player(other);
            }
        }
        if (clicked == null) return;
        Object target = clicked;
        fire(Kind.CLIQUE, u, Map.of("cible", clicked), (h, c) -> matchesUnit(eval(h.arg(), c), target) ? target : null);
    }

    private boolean matchesUnit(Object target, Object clicked) {
        if (target instanceof List<?> l) {
            for (Object o : snapshot(l)) if (matchesUnit(o, clicked)) return true;
            return false;
        }
        return eq(target, clicked);
    }

    void onTalk(User u, String text) {
        if (!hasHandler(Kind.DIT)) return;
        fire(Kind.DIT, u, Map.of("message", text), (h, c) -> {
            if (h.arg() == null) return Boolean.TRUE;
            return eq(eval(h.arg(), c), text.trim()) ? Boolean.TRUE : null;
        });
    }

    static final Set<String> KEYS = Set.of("gauche", "droite", "haut", "bas", "espace");

    /** les menus et panneaux ouverts chez chaque joueur : id → les libellés des boutons ([0] : rien), et s'ils restent ouverts */
    private record Choix(String[] labels, boolean garder) {}

    private final ConcurrentHashMap<Integer, ConcurrentHashMap<String, Choix>> choixOuverts = new ConcurrentHashMap<>();

    void ouvrirChoix(int uid, String id, List<String> labels, boolean garder) {
        String[] l = new String[labels.size() + 1];
        l[0] = "";
        for (int i = 0; i < labels.size(); i++) l[i + 1] = labels.get(i);
        ConcurrentHashMap<String, Choix> m = choixOuverts.computeIfAbsent(uid, k -> new ConcurrentHashMap<>());
        if (m.size() >= 50 && !m.containsKey(id)) m.clear();
        m.put(id, new Choix(l, garder));
    }

    /** Une réponse à un menu ou à un panneau : seulement s'il a bien été montré à ce joueur, avec ce bouton. */
    void onMenu(User u, String id, int choice, String ignoredLabel) {
        ConcurrentHashMap<String, Choix> m = choixOuverts.get(u.getUserInfo().getId());
        Choix ch = m == null ? null : m.get(id);
        if (ch == null || choice < 0 || choice >= ch.labels().length) return;
        if (!ch.garder() || choice == 0) m.remove(id);
        String label = ch.labels()[choice];
        fire(Kind.CHOISIT, u, Map.of("choix", (double) choice, "choix_texte", label, "menu_id", id), (h, c) -> {
            if (h.arg() == null) return Boolean.TRUE;
            return eq(eval(h.arg(), c), id) ? Boolean.TRUE : null;
        });
    }

    void onKey(User u, String key) {
        if (!KEYS.contains(key)) return;
        fire(Kind.TOUCHE, u, Map.of("touche", key), (h, c) -> {
            if (h.arg() == null) return Boolean.TRUE;
            return eq(eval(h.arg(), c), key) ? Boolean.TRUE : null;
        });
    }

    /** Le script écoute-t-il le clavier ? (le client n'envoie les flèches qu'alors) */
    boolean wantsKeys() {
        return hasHandler(Kind.TOUCHE);
    }

    private boolean hasHandler(Kind k) {
        for (Handler h : prog.handlers()) if (h.kind() == k) return true;
        return false;
    }

    private Set<Integer> idsAt(int x, int y) {
        Set<Integer> ids = new HashSet<>();
        try {
            for (UserItem it : room.getItemsAt(x, y)) ids.add(it.getId());
        } catch (RuntimeException ignored) {
        }
        return ids;
    }

    /** Ce qui, dans la cible, est sur la case (x, y) : le furni, la case ou la zone ; null si rien. */
    private Object keyAt(Object target, int x, int y, Set<Integer> idsAt) {
        if (target instanceof Furni f) return idsAt.contains(f.id()) ? f : null;
        if (target instanceof Tile t) return t.x() == x && t.y() == y ? t : null;
        if (target instanceof Zone z) return z.contains(x, y) ? z : null;
        if (target instanceof String s) {
            String want = Lexer.fold(s);
            for (int id : idsAt) {
                UserItem it = room.getUserItem(id);
                if (it != null && Lexer.fold(it.getBaseItem().getName()).equals(want)) return new Furni(id);
            }
            return null;
        }
        if (target instanceof List<?> l) {
            for (Object o : snapshot(l)) {
                Object k = keyAt(o, x, y, idsAt);
                if (k != null) return k;
            }
        }
        return null;
    }

    private boolean matchesFurni(Object target, UserItem item) {
        if (target instanceof Furni f) return f.id() == item.getId();
        if (target instanceof String s) return Lexer.fold(item.getBaseItem().getName()).equals(Lexer.fold(s));
        if (target instanceof Tile t) return t.x() == item.getX() && t.y() == item.getY();
        if (target instanceof Zone z) return z.contains(item.getX(), item.getY());
        if (target instanceof List<?> l) {
            for (Object o : snapshot(l)) if (matchesFurni(o, item)) return true;
        }
        return false;
    }

    // --- instructions -------------------------------------------------------------------------
    private void step(Ctx c, int line) {
        if (!running) throw new StopSignal();
        if (++c.steps > MAX_STEPS)
            throw new ScriptError(line, "trop d'instructions d'affilée (boucle sans fin ? ajoute un « attendre »)");
        if ((c.steps & 1023) == 0) {
            if (Thread.currentThread().isInterrupted()) throw new StopSignal();
            if (room != null) budget(1024);
        }
    }

    // Le budget de calcul de la room, tous fils confondus : au-delà, les fils du script attendent la seconde suivante.
    // Un script ne peut donc pas prendre plus que sa part du processeur, même avec 300 fils et des « attendre » courts.
    static final long MAX_STEPS_PER_SEC = 1_000_000;
    private long budgetWindow, budgetUsed;
    private long budgetWarn;

    private void budget(long n) {
        long wait;
        synchronized (this) {
            long now = System.currentTimeMillis();
            if (now - budgetWindow >= 1000) {
                budgetWindow = now;
                budgetUsed = 0;
            }
            budgetUsed += n;
            wait = budgetUsed > MAX_STEPS_PER_SEC ? budgetWindow + 1000 - now : 0;
            if (wait > 0 && now - budgetWarn > 10_000) {
                budgetWarn = now;
                plugin.log(roomId, "warn", "le script calcule beaucoup (plus de " + MAX_STEPS_PER_SEC + " instructions par seconde) : il est ralenti");
            }
        }
        if (wait > 0) {
            try {
                Thread.sleep(wait);
            } catch (InterruptedException e) {
                throw new StopSignal();
            }
            if (!running) throw new StopSignal();
        }
    }

    // Le rythme des actions sur la room et les joueurs (dire, tp, etat, effet, menu…) : 400 par seconde au plus ;
    // au-delà, le fil attend la seconde suivante.
    static final int MAX_ACTIONS_PER_SEC = 400;
    private long actWindow;
    private int actUsed;

    private void cadence() {
        long wait;
        synchronized (this) {
            long now = System.currentTimeMillis();
            if (now - actWindow >= 1000) {
                actWindow = now;
                actUsed = 0;
            }
            wait = ++actUsed > MAX_ACTIONS_PER_SEC ? actWindow + 1000 - now : 0;
        }
        if (wait > 0) {
            try {
                Thread.sleep(wait);
            } catch (InterruptedException e) {
                throw new StopSignal();
            }
            if (!running) throw new StopSignal();
        }
    }

    void exec(List<Stmt> body, Ctx c) {
        for (Stmt s : body) execStmt(s, c);
    }

    private void execStmt(Stmt s, Ctx c) {
        step(c, s.line());
        switch (s) {
            case Assign a -> assign(a, c);
            case Local l -> c.locals.put(l.name(), eval(l.value(), c));
            case If i -> {
                for (int k = 0; k < i.conds().size(); k++) {
                    if (truthy(eval(i.conds().get(k), c))) {
                        exec(i.bodies().get(k), c);
                        return;
                    }
                }
                exec(i.otherwise(), c);
            }
            case While w -> {
                try {
                    while (truthy(eval(w.cond(), c))) {
                        step(c, w.line());
                        exec(w.body(), c);
                    }
                } catch (BreakSignal ignored) {
                }
            }
            case ForEach f -> {
                Object iter = eval(f.iter(), c);
                if (iter instanceof Dict d) iter = keysOf(d); // pour chaque clé dans le dictionnaire
                if (!(iter instanceof List<?> l)) throw new ScriptError(f.line(), "« pour chaque » a besoin d'une liste ou d'un dictionnaire, pas de " + typeName(iter));
                try {
                    for (Object o : snapshot(l)) {
                        step(c, f.line());
                        c.locals.put(f.var(), o);
                        exec(f.body(), c);
                    }
                } catch (BreakSignal ignored) {
                }
            }
            case ForRange f -> {
                // comme dans les autres langages : « pour i de 1 a 0 » ne tourne pas ; pour descendre, « pas -1 »
                double from = num(eval(f.from(), c), f.line()), to = num(eval(f.to(), c), f.line());
                double stepv = f.step() == null ? 1 : num(eval(f.step(), c), f.line());
                if (stepv == 0) throw new ScriptError(f.line(), "« pas 0 » : la boucle ne finirait jamais");
                try {
                    for (double v = from; stepv > 0 ? v <= to : v >= to; v += stepv) {
                        step(c, f.line());
                        c.locals.put(f.var(), v);
                        exec(f.body(), c);
                    }
                } catch (BreakSignal ignored) {
                }
            }
            case Repeat r -> {
                long n = (long) num(eval(r.count(), c), r.line());
                try {
                    for (long k = 0; k < n; k++) {
                        step(c, r.line());
                        exec(r.body(), c);
                    }
                } catch (BreakSignal ignored) {
                }
            }
            case Wait w -> {
                if (c.noWait) throw new ScriptError(w.line(), "« attendre » n'est pas permis ici");
                double sec = num(eval(w.amount(), c), w.line()) * w.factor();
                sec = Math.max(0, Math.min(3600, sec));
                if (room != null) sec = Math.max(MIN_WAIT, sec);   // « attendre 0 » ne doit pas offrir un budget neuf à volonté
                c.steps = 0;
                try {
                    if (room != null) Thread.sleep((long) (sec * 1000));
                } catch (InterruptedException e) {
                    throw new StopSignal();
                }
                if (!running) throw new StopSignal();
            }
            case Stop st -> throw new StopSignal();
            case Break b -> throw new BreakSignal();
            case Return r -> throw new ReturnSignal(r.value() == null ? null : eval(r.value(), c));
            case Cmd cmd -> command(cmd, c);
            case ExprStmt e -> eval(e.e(), c);
            default -> throw new ScriptError(s.line(), "instruction inconnue");
        }
    }

    private void assign(Assign a, Ctx c) {
        Object value = eval(a.value(), c);
        if (!a.op().equals("=")) {
            Object old = eval(a.target(), c);
            value = a.op().equals("+=") ? add(old, value, a.line()) : num(old, a.line()) - num(value, a.line());
        }
        switch (a.target()) {
            case Var v -> {
                if (c.locals.containsKey(v.name()) || v.name().equals("moi") || v.name().equals("furni")
                        || v.name().equals("message")) {
                    c.locals.put(v.name(), value);
                } else {
                    globals.put(v.name(), value == null ? NIL : value);
                }
            }
            case Get g -> setProp(eval(g.obj(), c), g.name(), value, g.line());
            case Index ix -> {
                Object obj = eval(ix.obj(), c);
                if (obj instanceof Dict d) {
                    if (!d.put(text(eval(ix.idx(), c)), value)) throw new ScriptError(ix.line(), "dictionnaire plein (" + Dict.MAX + " clés)");
                    return;
                }
                if (obj instanceof Player || obj instanceof Npc || obj instanceof Sprite) {
                    String name = Lexer.fold(text(eval(ix.idx(), c)));
                    if (!name.matches("[a-z_][a-z0-9_]{0,40}")) throw new ScriptError(ix.line(), "nom de variable « " + name + " » invalide");
                    setProp(obj, name, value, ix.line());
                    return;
                }
                if (!(obj instanceof List<?> l)) throw new ScriptError(ix.line(), "[…] s'utilise sur une liste ou un dictionnaire");
                int i = index(l, eval(ix.idx(), c), ix.line());
                @SuppressWarnings("unchecked")
                List<Object> lo = (List<Object>) l;
                synchronized (lo) {
                    lo.set(i, value);
                }
            }
            default -> throw new ScriptError(a.line(), "affectation impossible");
        }
    }

    // --- expressions --------------------------------------------------------------------------
    Object eval(Expr e, Ctx c) {
        return switch (e) {
            case Num n -> n.v();
            case Str s -> s.v();
            case Lit l -> l.v();
            case Interp in -> {
                StringBuilder sb = new StringBuilder();
                for (Expr part : in.parts()) {
                    sb.append(text(eval(part, c)));
                    if (sb.length() > MAX_TEXT) throw new ScriptError(in.line(), "texte trop long (" + MAX_TEXT + " caractères max)");
                }
                yield sb.toString();
            }
            case Var v -> lookup(v, c);
            case TagRef t -> room == null
                    ? new ArrayList<Object>(testTags.getOrDefault(t.name(), List.of()))
                    : new ArrayList<Object>(plugin.taggedFurni(room, t.name()));
            case ListLit l -> {
                List<Object> out = newList();
                for (Expr item : l.items()) out.add(eval(item, c));
                yield out;
            }
            case DictLit d -> {
                Dict out = new Dict();
                for (int i = 0; i < d.keys().size(); i++) out.put(d.keys().get(i), eval(d.values().get(i), c));
                yield out;
            }
            case Bin b -> binary(b, c);
            case Un u -> u.op().equals("non") ? !truthy(eval(u.a(), c)) : -num(eval(u.a(), c), u.line());
            case Get g -> getProp(eval(g.obj(), c), g.name(), g.line());
            case Index ix -> {
                Object obj = eval(ix.obj(), c);
                if (obj instanceof String s) {
                    int i = (int) num(eval(ix.idx(), c), ix.line());
                    if (i < 1 || i > s.length()) yield null;
                    yield String.valueOf(s.charAt(i - 1));
                }
                if (obj instanceof Dict d) yield d.get(text(eval(ix.idx(), c)));
                if (obj instanceof Player || obj instanceof Npc || obj instanceof Sprite)
                    yield getProp(obj, Lexer.fold(text(eval(ix.idx(), c))), ix.line()); // j["niveau"] = j.niveau
                if (!(obj instanceof List<?> l)) throw new ScriptError(ix.line(), "[…] s'utilise sur une liste ou un dictionnaire, pas sur " + typeName(obj));
                List<Object> snap = snapshot(l);
                double d = num(eval(ix.idx(), c), ix.line());
                int i = (int) d;
                if (i < 0) i = snap.size() + 1 + i; // l[-1] : le dernier
                yield (i >= 1 && i <= snap.size()) ? snap.get(i - 1) : null;
            }
            case Call call -> call(call, c);
            default -> throw new ScriptError(e.line(), "expression inconnue");
        };
    }

    private Object lookup(Var v, Ctx c) {
        if (c.locals.containsKey(v.name())) return c.locals.get(v.name());
        Object g = globals.get(v.name());
        if (g != null) return g == NIL ? null : g;
        return switch (v.name()) {
            case "joueurs" -> players();
            case "moi", "furni", "message" -> null;
            default -> null;
        };
    }

    private Object binary(Bin b, Ctx c) {
        String op = b.op();
        if (op.equals("ou")) return truthy(eval(b.a(), c)) || truthy(eval(b.b(), c));
        if (op.equals("et")) return truthy(eval(b.a(), c)) && truthy(eval(b.b(), c));
        Object x = eval(b.a(), c), y = eval(b.b(), c);
        int line = b.line();
        return switch (op) {
            case "+" -> add(x, y, line);
            case "-" -> num(x, line) - num(y, line);
            case "*" -> num(x, line) * num(y, line);
            case "/" -> {
                double d = num(y, line);
                if (d == 0) throw new ScriptError(line, "division par zéro");
                yield num(x, line) / d;
            }
            case "%" -> {
                double d = num(y, line);
                if (d == 0) throw new ScriptError(line, "modulo par zéro");
                double r = num(x, line) % d;
                yield r < 0 ? r + Math.abs(d) : r;
            }
            case "==" -> eq(x, y);
            case "!=" -> !eq(x, y);
            case "<", ">", "<=", ">=" -> {
                // comparaison numérique « normale » : -0 et 0 sont égaux (Double.compare les distingue)
                double dx = 0, dy = 0;
                boolean str = x instanceof String sx0 && y instanceof String;
                if (!str) {
                    dx = num(x, line);
                    dy = num(y, line);
                }
                int cmp = str ? ((String) x).compareToIgnoreCase((String) y) : (dx < dy ? -1 : (dx > dy ? 1 : 0));
                yield switch (op) {
                    case "<" -> cmp < 0;
                    case ">" -> cmp > 0;
                    case "<=" -> cmp <= 0;
                    default -> cmp >= 0;
                };
            }
            case "dans" -> contains(y, x);
            default -> throw new ScriptError(line, "opérateur inconnu " + op);
        };
    }

    static List<Object> keysOf(Dict d) {
        List<Object> out = newList();
        for (Object[] e : d.entries()) out.add(e[0]);
        return out;
    }

    private Object add(Object x, Object y, int line) {
        if (x instanceof Dict dx) {
            // {a: 1} + {b: 2} : un nouveau dictionnaire avec les deux (la droite gagne)
            if (!(y instanceof Dict dy)) throw new ScriptError(line, "on ne peut ajouter qu'un dictionnaire à un dictionnaire");
            Dict out = new Dict();
            for (Object[] e : dx.entries()) out.put((String) e[0], e[1]);
            for (Object[] e : dy.entries()) out.put((String) e[0], e[1]);
            return out;
        }
        if (x instanceof List<?> lx) {
            List<Object> sx = snapshot(lx), sy = y instanceof List<?> ly ? snapshot(ly) : null;
            if (sx.size() + (sy == null ? 1 : sy.size()) > MAX_LIST) throw new ScriptError(line, "liste trop longue (" + MAX_LIST + " max)");
            List<Object> out = newList();
            out.addAll(sx);
            if (sy != null) out.addAll(sy);
            else out.add(y);
            return out;
        }
        if (x instanceof String || y instanceof String || x instanceof Player || y instanceof Player
                || x instanceof Npc || y instanceof Npc) {
            String tx = text(x), ty = text(y);
            if ((long) tx.length() + ty.length() > MAX_TEXT) throw new ScriptError(line, "texte trop long (" + MAX_TEXT + " caractères max)");
            return tx + ty;
        }
        return num(x, line) + num(y, line);
    }

    /** item dans conteneur : élément d'une liste, morceau d'un texte, joueur sur une case / zone / un furni. */
    private boolean contains(Object container, Object item) {
        if (container == null) return false;
        if (container instanceof Dict d) return d.has(text(item));
        if ((item instanceof Player || item instanceof Npc) && !(container instanceof String)) {
            if (container instanceof List<?> l) {
                for (Object o : snapshot(l)) {
                    if (o instanceof Player || o instanceof Npc ? eq(o, item) : isOn(item, o)) return true;
                }
                return false;
            }
            return isOn(item, container);
        }
        if (container instanceof List<?> l) {
            for (Object o : snapshot(l)) if (eq(o, item)) return true;
            return false;
        }
        if (container instanceof String s) return s.toLowerCase(Locale.ROOT).contains(text(item).toLowerCase(Locale.ROOT));
        if (item instanceof Furni f) {
            UserItem it = room.getUserItem(f.id());
            return it != null && matchesFurni(container, it);
        }
        if (item instanceof Tile t) return keyAt(container, t.x(), t.y(), idsAt(t.x(), t.y())) != null;
        return eq(container, item);
    }

    private boolean isOn(Object who, Object target) {
        RoomUnit unit = unitOf(who);
        if (unit == null) return false;
        int x = unit.getX(), y = unit.getY();
        return keyAt(target, x, y, idsAt(x, y)) != null;
    }

    /** L'avatar d'un joueur ou d'un bot du script (null s'il n'est plus là). */
    RoomUnit unitOf(Object o) {
        if (room == null) return null; // mode test
        if (o instanceof Player p) {
            User u = room.getUser(p.id());
            return u == null ? null : u.getRoomUnit();
        }
        if (o instanceof Npc n) {
            Bot b = bots.get(n.id());
            return b == null ? null : b.getRoomUnit();
        }
        return null;
    }

    // --- propriétés ---------------------------------------------------------------------------
    private Object getProp(Object obj, String name, int line) {
        switch (obj) {
            case Player p -> {
                switch (name) {
                    case "nom" -> {
                        return p.name();
                    }
                    case "look" -> {
                        // le vrai look du joueur (même s'il porte un costume)
                        if (room == null) return "hd-180-1.ch-215-110.lg-275-110.sh-290-110.hr-115-1045";
                        User u = room.getUser(p.id());
                        return u == null ? null : u.getUserInfo().getLook();
                    }
                    case "costume" -> {
                        return costumes.get(p.id());
                    }
                    case "en3d" -> {
                        return doomSession != 0 && doomPilot == p.id();
                    }
                    case "id" -> {
                        return (double) p.id();
                    }
                    case "x", "y" -> {
                        if (room == null) return null; // mode test : pas d'avatar
                        User u = room.getUser(p.id());
                        if (u == null || u.getRoomUnit() == null) return null;
                        return (double) (name.equals("x") ? u.getRoomUnit().getX() : u.getRoomUnit().getY());
                    }
                    case "case" -> {
                        if (room == null) return null;
                        User u = room.getUser(p.id());
                        if (u == null || u.getRoomUnit() == null) return null;
                        return new Tile(u.getRoomUnit().getX(), u.getRoomUnit().getY());
                    }
                    case "present", "la" -> {
                        if (room == null) return true; // mode test : le testeur est là
                        return room.getUser(p.id()) != null;
                    }
                    case "assis" -> {
                        if (room == null) return testAssis.contains(p.id());
                        User u = room.getUser(p.id());
                        RoomUnit ru = u == null ? null : u.getRoomUnit();
                        return ru != null && (ru.hasStatus(polaris.hotel.rooms.RoomUnitStatus.SIT) || ru.hasStatus(polaris.hotel.rooms.RoomUnitStatus.SIT_IN));
                    }
                    default -> {
                        Map<String, Object> vars = playerVars.get(p.id());
                        Object v = vars == null ? null : vars.get(name);
                        return v == NIL ? null : v;
                    }
                }
            }
            case Npc n -> {
                Bot b = bots.get(n.id());
                RoomUnit unit = b == null ? null : b.getRoomUnit();
                switch (name) {
                    case "id" -> {
                        return (double) n.id();
                    }
                    case "nom" -> {
                        return b == null ? null : b.getName();
                    }
                    case "look" -> {
                        if (room == null) return "hd-180-1361.ch-215-1218.lg-275-110.sh-290-110";
                        return b == null ? null : b.getFigure();
                    }
                    case "present", "la", "vivant" -> {
                        return unit != null;
                    }
                    case "x", "y" -> {
                        if (unit == null) return null;
                        return (double) (name.equals("x") ? unit.getX() : unit.getY());
                    }
                    case "case" -> {
                        return unit == null ? null : new Tile(unit.getX(), unit.getY());
                    }
                    case "bouge" -> {
                        return unit != null && unit.isWalking();
                    }
                    default -> {
                        Map<String, Object> vars = botVars.get(n.id());
                        Object v = vars == null ? null : vars.get(name);
                        return v == NIL ? null : v;
                    }
                }
            }
            case Furni f -> {
                if (name.equals("id")) return (double) f.id();
                if (room == null && name.equals("etat")) return (double) testStates.getOrDefault(f.id(), 0);
                if (room == null) {
                    Object[] d = testFurni.get(f.id());
                    if (d == null) return null;
                    return switch (name) {
                        case "x" -> (double) (int) d[0];
                        case "y" -> (double) (int) d[1];
                        case "z", "hauteur" -> d[2];
                        case "rot", "rotation" -> (double) (int) d[3];
                        case "type", "nom" -> d[4];
                        case "case" -> new Tile((int) d[0], (int) d[1]);
                        default -> null;
                    };
                }
                UserItem it = room.getUserItem(f.id());
                if (it == null) return null;
                return switch (name) {
                    case "x" -> (double) it.getX();
                    case "y" -> (double) it.getY();
                    case "z", "hauteur" -> it.getZ();
                    case "rot", "rotation" -> (double) it.getRotation();
                    case "type", "nom" -> it.getBaseItem().getName();
                    case "case" -> new Tile(it.getX(), it.getY());
                    case "etat" -> {
                        String ex = it.getExtradata();
                        try {
                            yield Double.parseDouble(ex);
                        } catch (Exception e) {
                            yield ex;
                        }
                    }
                    default -> throw new ScriptError(line, "un furni n'a pas de propriété « " + name + " » (x, y, z, rot, type, etat, case)");
                };
            }
            case Tile t -> {
                return switch (name) {
                    case "x" -> (double) t.x();
                    case "y" -> (double) t.y();
                    default -> throw new ScriptError(line, "une case n'a que x et y");
                };
            }
            case List<?> l -> {
                if (name.equals("longueur") || name.equals("taille")) return (double) l.size();
                throw new ScriptError(line, "une liste n'a que .longueur");
            }
            case Dict d -> {
                return d.get(name);
            }
            case Sprite sp -> {
                return spriteProp(sp, name);
            }
            case String s -> {
                if (name.equals("longueur") || name.equals("taille")) return (double) s.length();
                throw new ScriptError(line, "un texte n'a que .longueur");
            }
            case null -> throw new ScriptError(line, "« rien » n'a pas de propriété « " + name + " »");
            default -> throw new ScriptError(line, typeName(obj) + " n'a pas de propriété « " + name + " »");
        }
    }

    private void setProp(Object obj, String name, Object value, int line) {
        if (obj instanceof Dict d) {
            if (!d.put(name, value)) throw new ScriptError(line, "dictionnaire plein (" + Dict.MAX + " clés)");
            return;
        }
        if (obj instanceof Sprite sp) {
            setSpriteProp(sp, name, value, line);
            return;
        }
        if (obj instanceof Player p) {
            if (Set.of("nom", "id", "x", "y", "case", "present", "la", "look", "costume", "en3d", "assis").contains(name))
                throw new ScriptError(line, "« " + name + " » d'un joueur ne se change pas (tp pour le déplacer, costume pour l'habiller)");
            playerVars.computeIfAbsent(p.id(), k -> new ConcurrentHashMap<>()).put(name, value == null ? NIL : value);
            return;
        }
        if (obj instanceof Npc n) {
            if (Set.of("nom", "id", "x", "y", "case", "present", "la", "vivant", "bouge", "look").contains(name))
                throw new ScriptError(line, "« " + name + " » d'un bot ne se change pas (pour un autre look : un nouveau bot avec creer_bot)");
            botVars.computeIfAbsent(n.id(), k -> new ConcurrentHashMap<>()).put(name, value == null ? NIL : value);
            return;
        }
        if (obj instanceof Furni f && name.equals("etat")) {
            UserItem it = room.getUserItem(f.id());
            if (it != null) setState(it, (int) num(value, line));
            return;
        }
        throw new ScriptError(line, "impossible de changer « " + name + " » de " + typeName(obj));
    }

    // --- fonctions ----------------------------------------------------------------------------
    private Object call(Call call, Ctx c) {
        int line = call.line();
        Func f = prog.funcs().get(call.name());
        if (f != null) {
            if (call.args().size() != f.params().size())
                throw new ScriptError(line, call.name() + " attend " + f.params().size() + " valeur(s)");
            if (c.depth >= MAX_DEPTH) throw new ScriptError(line, "trop d'appels imbriqués (récursion sans fin ?)");
            Ctx inner = new Ctx();
            inner.depth = c.depth + 1;
            inner.steps = c.steps;
            inner.noWait = c.noWait;
            for (String k : List.of("moi", "furni", "message"))
                if (c.locals.containsKey(k)) inner.locals.put(k, c.locals.get(k));
            for (int i = 0; i < f.params().size(); i++) inner.locals.put(f.params().get(i), eval(call.args().get(i), c));
            try {
                exec(f.body(), inner);
                return null;
            } catch (ReturnSignal r) {
                return r.value;
            } finally {
                c.steps = inner.steps;
            }
        }
        List<Object> a = new ArrayList<>();
        for (Expr e : call.args()) a.add(eval(e, c));
        return Builtins.call(this, call.name().toLowerCase(Locale.ROOT), a, line);
    }

    // --- commandes ----------------------------------------------------------------------------
    /** Les joueurs visés : un joueur (ou une liste de joueurs) en premier argument, sinon « moi ». */
    private List<Object> targets(List<Object> a, int restMin, Ctx c, String cmd, int line, boolean required) {
        if (a.size() > restMin && !a.isEmpty()) {
            Object first = a.get(0);
            if (first instanceof Player || first instanceof Npc) {
                a.remove(0);
                return List.of(first);
            }
            if (first instanceof List<?> l && snapshot(l).stream().allMatch(o -> o instanceof Player || o instanceof Npc)
                    && (!l.isEmpty() || a.size() > restMin)) {
                a.remove(0);
                return snapshot(l);
            }
            if (first == null && a.size() > restMin) {
                a.remove(0);
                return List.of();
            }
        }
        Object moi = c.locals.get("moi");
        if (moi instanceof Player p) return List.of((Object) p);
        if (required) throw new ScriptError(line, "« " + cmd + " » : quel joueur ? (ici il n'y a pas de « moi », écris par ex. « " + cmd + " j, … »)");
        return List.of();
    }

    private void command(Cmd cmd, Ctx c) {
        int line = cmd.line();
        List<Object> a = new ArrayList<>();
        for (Expr e : cmd.args()) a.add(eval(e, c));
        if (cmd.name().equals("verifier")) {
            if (a.isEmpty()) throw new ScriptError(line, "verifier condition [, \"message\"]");
            if (room == null) testChecks++;
            if (!truthy(a.get(0))) {
                String msg = "ligne " + line + " : " + (a.size() > 1 ? text(a.get(1)) : "vérification ratée");
                if (room == null) testFailures.add(msg);
                else plugin.log(roomId, "warn", "vérification ratée, " + msg);
            }
            return;
        }
        if (room != null && !cmd.name().equals("peindre")) cadence();
        if (UI_COMMANDS.contains(cmd.name())) {
            uiCommand(cmd.name(), a, c, line);
            return;
        }
        if (cmd.name().equals("fresque") || cmd.name().equals("peindre") || cmd.name().equals("fresque_effacer")) {
            fresqueCommand(cmd.name(), a, line);
            return;
        }
        if (cmd.name().equals("doom")) {
            doomCommand(a, line);
            return;
        }
        if (cmd.name().equals("ecran3d")) {
            ecran3d(a, line);
            return;
        }
        if ((cmd.name().equals("deplacer") || cmd.name().equals("supprimer")) && !a.isEmpty() && allSprites(a.get(0))) {
            spriteCommand(cmd.name(), a, line);
            return;
        }
        if (cmd.name().equals("costume")) {
            costumeCommand(a, c, line);
            return;
        }
        if (cmd.name().equals("marcher_au_clic")) {
            List<Object> ts = optTargets(a, 1);
            if (a.isEmpty()) throw new ScriptError(line, "marcher_au_clic vrai|faux  ou  marcher_au_clic j, vrai|faux");
            boolean on = truthy(a.get(0));
            if (ts == null) {
                walkBlockedAll = !on;
                walkBlocked.clear();
                walkAllowed.clear();
            } else {
                for (Object t : ts) {
                    if (!(t instanceof Player p)) continue;
                    if (on) {
                        walkBlocked.remove(p.id());
                        walkAllowed.add(p.id());
                    } else {
                        walkAllowed.remove(p.id());
                        walkBlocked.add(p.id());
                    }
                }
            }
            return;
        }
        if (room == null) {
            testCommand(cmd.name(), a, line);
            return;
        }
        switch (cmd.name()) {
            case "dire" -> {
                List<Object> ts = targets(a, 1, c, "dire", line, false);
                String msg = join(a);
                if (ts.isEmpty() && !c.locals.containsKey("moi")) announce(msg);
                for (Object t : ts) {
                    if (t instanceof Player p) whisper(room.getUser(p.id()), msg);
                    else if (t instanceof Npc n && bots.get(n.id()) != null && allowMsg()) bots.get(n.id()).talk(clip(msg));
                }
            }
            case "annoncer" -> announce(join(a));
            case "parler" -> {
                List<Object> ts = targets(a, 1, c, "parler", line, true);
                String msg = join(a);
                for (Object t : ts) {
                    if (!allowMsg()) break;
                    if (t instanceof Player) {
                        // jamais au nom d'un vrai joueur : ce serait lui faire dire n'importe quoi devant tout le monde
                        throw new ScriptError(line, "parler : seulement pour un bot du script (pour un joueur : dire)");
                    } else if (t instanceof Npc n && bots.get(n.id()) != null) {
                        bots.get(n.id()).talk(clip(msg));
                    }
                }
            }
            case "tp", "marcher" -> {
                String name = cmd.name();
                List<Object> ts = targets(a, 1, c, name, line, true);
                if (a.isEmpty()) throw new ScriptError(line, name + " : où ? (ex. « " + name + " #depart » ou « " + name + " z, case(3, 4) »)");
                for (Object t : ts) {
                    RoomUnit unit = unitOf(t);
                    if (unit == null) continue;
                    Tile dest = tileOf(a.get(0), line);
                    if (dest == null) continue;
                    RoomTile rt = room.getLayout().getTile((short) dest.x(), (short) dest.y());
                    if (rt == null) throw new ScriptError(line, name + " : la case (" + dest.x() + ", " + dest.y() + ") n'est pas dans la room");
                    if (name.equals("tp")) WiredEffectTeleport.teleportUnitToTile(unit, rt);
                    else unit.setGoalLocation(rt);
                }
            }
            case "effet" -> {
                List<Object> ts = targets(a, 1, c, "effet", line, true);
                if (a.isEmpty()) throw new ScriptError(line, "effet : quel numéro ? (0 pour enlever)");
                int id = (int) num(a.get(0), line);
                if (owner != null) {
                    String why = plugin.policy().checkEffect(owner, id);
                    if (why != null) throw new ScriptError(line, "effet : " + why);
                }
                for (Object t : ts) {
                    RoomUnit unit = unitOf(t);
                    if (unit != null) room.giveEffect(unit, id, -1);
                }
            }
            case "geler", "liberer", "expulser" -> {
                List<Object> ts = targets(a, 0, c, cmd.name(), line, true);
                for (Object t : ts) {
                    if (!(t instanceof Player p)) continue;
                    User u = room.getUser(p.id());
                    if (u == null || u.getRoomUnit() == null) continue;
                    RoomUnit unit = u.getRoomUnit();
                    switch (cmd.name()) {
                        case "geler" -> {
                            if (!WiredFreezeUtil.isFrozen(unit)) WiredFreezeUtil.freeze(room, unit, 218, false);
                        }
                        case "liberer" -> {
                            if (WiredFreezeUtil.isFrozen(unit)) WiredFreezeUtil.unfreeze(room, unit);
                        }
                        default -> {
                            if (!room.isOwner(u) && !u.hasPermission("acc_unkickable")) room.kickUser(u, false);
                        }
                    }
                }
            }
            case "supprimer" -> {
                if (a.isEmpty()) throw new ScriptError(line, "supprimer : quel bot ou furni posé ?");
                for (Object o : flatten(a.get(0))) {
                    if (o == null) continue;
                    if (o instanceof Sprite sp) {
                        removeSprite(sp.id());
                        continue;
                    }
                    if (o instanceof Furni f) {
                        UserItem it = placed.remove(f.id());
                        if (it == null) throw new ScriptError(line, "supprimer : seuls les furnis posés par le script (poser) se suppriment");
                        removePlaced(List.of(it));
                        continue;
                    }
                    if (!(o instanceof Npc n)) throw new ScriptError(line, "supprimer : seuls les bots et furnis créés par le script se suppriment");
                    Bot b = bots.remove(n.id());
                    if (b != null) removeBot(b);
                    botVars.remove(n.id());
                }
            }
            case "barre" -> {
                if (a.isEmpty()) throw new ScriptError(line, "barre : ex. « barre z, z.pv, 2 » ou « barre z, rien »");
                Object target = a.get(0);
                Object v = a.size() > 1 ? a.get(1) : null;
                for (Object o : flatten(target)) {
                    String key = barKey(o, line);
                    if (key == null) continue;
                    if (v == null) {
                        bars.remove("b:" + key);
                    } else {
                        double max = a.size() > 2 ? num(a.get(2), line) : 100;
                        String label = a.size() > 3 ? text(a.get(3)) : "";
                        String[] k = key.split(":");
                        bars.put("b:" + key, new Bar("b", Integer.parseInt(k[0]), Integer.parseInt(k[1]), num(v, line), max, clip(label), ""));
                    }
                }
                overlayChanged();
            }
            case "etiquette" -> {
                if (a.isEmpty()) throw new ScriptError(line, "etiquette : ex. « etiquette z, \"♔\" » ou « etiquette z, rien »");
                Object t = a.size() > 1 ? a.get(1) : null;
                String color = a.size() > 2 ? text(a.get(2)) : "#ffffff";
                if (!color.matches("#[0-9a-fA-F]{3,8}|[a-z]{3,20}")) color = "#ffffff";
                for (Object o : flatten(a.get(0))) {
                    String key = barKey(o, line);
                    if (key == null) continue;
                    if (t == null) {
                        bars.remove("l:" + key);
                    } else {
                        String[] k = key.split(":");
                        bars.put("l:" + key, new Bar("l", Integer.parseInt(k[0]), Integer.parseInt(k[1]), 0, 0, clip(text(t)), color));
                    }
                }
                overlayChanged();
            }
            case "projectile" -> {
                if (a.size() < 2) throw new ScriptError(line, "projectile de, vers [, \"couleur\" [, taille [, \"explosion\"]]]");
                String from = barKey(a.get(0), line), to = barKey(a.get(1), line);
                if (from == null || to == null) return;
                String color = a.size() > 2 ? text(a.get(2)) : "#ffe066";
                if (!color.matches("#[0-9a-fA-F]{3,8}|[a-z]{3,20}")) color = "#ffe066";
                int size = a.size() > 3 ? (int) Math.max(2, Math.min(40, num(a.get(3), line))) : 6;
                boolean boom = a.size() > 4 && truthy(a.get(4));
                plugin.broadcastFx(this, from, to, color, size, boom);
            }
            case "menu" -> {
                List<Object> ts = targets(a, 2, c, "menu", line, true);
                if (a.size() < 3 || !(a.get(2) instanceof List<?> opts))
                    throw new ScriptError(line, "menu j, \"id\", \"Titre\", [\"choix 1\", \"choix 2\"]");
                List<String> labels = new ArrayList<>();
                for (Object o : snapshot(opts)) labels.add(clip(text(o)));
                String mid = clipTo(text(a.get(0)), 40);
                List<String> shown = labels.subList(0, Math.min(labels.size(), 10));
                for (Object t : ts) {
                    if (t instanceof Player p) {
                        User u = room.getUser(p.id());
                        if (u == null || !allowUi()) continue;
                        ouvrirChoix(p.id(), mid, shown, false);
                        plugin.sendMenu(u, mid, clip(text(a.get(1))), shown);
                    }
                }
            }
            case "hud" -> {
                hud = a.isEmpty() || a.get(0) == null ? "" : clip(join(a));
                overlayChanged();
            }
            case "basculer" -> {
                if (a.isEmpty()) throw new ScriptError(line, "basculer : quels furnis ?");
                for (UserItem it : items(a.get(0), line)) {
                    int count = Math.max(1, it.getBaseItem().getStateCount());
                    int cur;
                    try {
                        cur = Integer.parseInt(it.getExtradata().trim());
                    } catch (Exception e) {
                        cur = 0;
                    }
                    setState(it, (cur + 1) % count);
                }
            }
            case "etat" -> {
                if (a.size() < 2) throw new ScriptError(line, "etat : il faut les furnis et l'état (ex. « etat #lampe, 1 »)");
                int s = (int) num(a.get(1), line);
                for (UserItem it : items(a.get(0), line)) setState(it, s);
            }
            case "deplacer" -> {
                if (a.size() < 2) throw new ScriptError(line, "deplacer : ex. « deplacer #bloc, case(3, 4) » ou « deplacer #bloc, 3, 4 »");
                Tile t = a.get(1) instanceof Tile tt ? tt : (a.size() >= 3 ? new Tile((int) num(a.get(1), line), (int) num(a.get(2), line)) : tileOf(a.get(1), line));
                List<UserItem> its = items(a.get(0), line);
                if (its.isEmpty() || t == null) return;
                RoomTile rt = room.getLayout().getTile((short) t.x(), (short) t.y());
                if (rt == null) throw new ScriptError(line, "deplacer : la case (" + t.x() + ", " + t.y() + ") n'est pas dans la room");
                UserItem it = its.get(0);
                int rot = a.size() >= 4 ? (int) num(a.get(3), line) : it.getRotation();
                Object res = room.moveFurniTo(it, rt, rot, null);
                if (res != null && !res.toString().equals("NONE"))
                    plugin.log(roomId, "warn", "ligne " + line + " : déplacement refusé (" + res + ")");
            }
            case "log" -> plugin.log(roomId, "log", join(a));
            default -> throw new ScriptError(line, "commande inconnue " + cmd.name());
        }
    }


    // --- les sons fabriqués par le navigateur ---------------------------------------------------------
    static final Set<String> KIT_SONS = Set.of("tir", "impact", "mort", "ramasser", "porte", "degats", "victoire", "boss", "levier",
            "magie", "pas");

    /** La télé de la room où passe DOOM : un furni et ses marges (ecran3d). */
    private void ecran3d(List<Object> a, int line) {
        Object t = a.isEmpty() ? null : a.get(0);
        if (t instanceof List<?> l) t = l.isEmpty() ? null : l.get(0);
        if (t == null) {
            screen3d = null;
                    if (doomOn) {
                doomOn = false;
                finDoom();
                envoyerDoomTous();
            }
            overlayChanged();
            return;
        }
        if (!(t instanceof Furni f))
            throw new ScriptError(line, "ecran3d un_furni [, {haut: 0.1, bas: 0.1, gauche: 0.1, droite: 0.1, pente: \"g\"|\"d\"|\"aucune\"}]  ou  ecran3d rien");
        int cat = 10;
        String pente = "";
        if (room != null) {
            UserItem it = room.getUserItem(f.id());
            if (it == null) throw new ScriptError(line, "ecran3d : ce furni n'est pas (ou plus) dans la room");
            if (it.getBaseItem().getType() == polaris.hotel.items.FurnitureType.WALL) {
                cat = 20;
                String wp = it.getWallPosition();
                pente = wp != null && wp.trim().endsWith("r") ? "d" : "g";
            }
        }
        JsonObject o = new JsonObject();
        o.addProperty("k", cat + ":" + f.id());
        double[] marges = {0.08, 0.08, 0.08, 0.08};
        String[] noms = {"haut", "droite", "bas", "gauche"};
        if (a.size() > 1 && a.get(1) instanceof Values.Dict d) {
            for (int i = 0; i < 4; i++) {
                Object v = d.get(noms[i]);
                if (v != null) marges[i] = clamp(num(v, line), 0, 0.45);
            }
            Object pv = d.get("pente");
            if (pv != null) {
                String ps = Lexer.fold(text(pv));
                pente = ps.startsWith("g") ? "g" : ps.startsWith("d") ? "d" : "";
            }
        } else if (a.size() > 1) throw new ScriptError(line, "ecran3d : les réglages sont un dictionnaire, ex. {haut: 0.1, bas: 0.2}");
        JsonArray m = new JsonArray();
        for (double v : marges) m.add(Math.round(v * 1000) / 1000.0);
        o.add("m", m);
        o.addProperty("p", pente);
        screen3d = o;
                overlayChanged();
    }

    /** Le joueur aux commandes de DOOM s'est levé (Échap). */
    void onQuitter3d(User u) {
        int uid = u.getUserInfo().getId();
        if (doomSession == 0 || doomPilot != uid) return;
        finDoom();
        envoyerDoomTous();
        if (hasHandler(Kind.QUITTE3D)) fire(Kind.QUITTE3D, u, Map.of(), null);
    }

    // --- Doom sur la télé : le vrai moteur (Chocolate Doom + Freedoom), dessiné par chaque client --------------
    // Le joueur aux commandes envoie ses commandes (une par tic, 35 par seconde) ; le serveur les garde et les relaie :
    // Doom est déterministe, donc chaque spectateur rejoue exactement la même partie sur sa télé.
    static final String DOOM_URL = "/client/roomscript-doom/";
    static final int DOOM_MAX_TICS = 35 * 60 * 30;          // 30 minutes de partie au plus
    private static final AtomicInteger DOOM_SEQ = new AtomicInteger((int) (System.currentTimeMillis() / 1000 % 1_000_000));
    private static final java.util.regex.Pattern DOOM_HEX = java.util.regex.Pattern.compile("([0-9a-f]{10}){1,140}");
    volatile boolean doomOn;
    volatile int doomSession, doomPilot;
    volatile int doomEpisode = 1, doomMap = 1, doomSkill = 3;
    private final StringBuilder doomCmds = new StringBuilder();
    private long doomStart;

    private void doomCommand(List<Object> a, int line) {
        Object t = a.isEmpty() ? null : a.get(0);
        if (t instanceof List<?> l) t = l.isEmpty() ? null : l.get(0);
        if (t == null || Boolean.FALSE.equals(t)) {
            doomOn = false;
            finDoom();
            envoyerDoomTous();
            return;
        }
        if (screen3d == null && room != null) throw new ScriptError(line, "doom : il faut d'abord une télé :  ecran3d furnis(\"ads_mtv_bigtv\")");
        if (Boolean.TRUE.equals(t)) {
            doomOn = true;
            finDoom();
            envoyerDoomTous();
            return;
        }
        if (!(t instanceof Player p))
            throw new ScriptError(line, "doom j [, {carte: \"E1M1\", niveau: 3}]  (une partie)  ·  doom vrai  (la télé montre Doom)  ·  doom rien");
        int ep = 1, map = 1, sk = 3;
        if (a.size() > 1 && a.get(1) instanceof Values.Dict d) {
            Object c = d.get("carte");
            if (c != null) {
                var m = java.util.regex.Pattern.compile("(?i)e([1-4])m([1-9])").matcher(text(c));
                if (!m.matches()) throw new ScriptError(line, "doom : la carte s'écrit « E1M1 » (épisodes 1 à 4, cartes 1 à 9)");
                ep = Integer.parseInt(m.group(1));
                map = Integer.parseInt(m.group(2));
            }
            Object n = d.get("niveau");
            if (n != null) sk = (int) clamp(num(n, line), 1, 5);
        } else if (a.size() > 1) throw new ScriptError(line, "doom : les réglages sont un dictionnaire, ex. {carte: \"E1M1\", niveau: 3}");
        if (room != null && room.getUser(p.id()) == null) return;
        synchronized (doomCmds) {
            doomCmds.setLength(0);
            doomOn = true;
            doomEpisode = ep;
            doomMap = map;
            doomSkill = sk;
            doomPilot = p.id();
            doomStart = System.currentTimeMillis();
            doomSession = DOOM_SEQ.incrementAndGet();
        }
        envoyerDoomTous();
    }

    /** La partie en cours s'arrête (la télé revient à Doom qui tourne tout seul, ou s'éteint). */
    void finDoom() {
        synchronized (doomCmds) {
            doomSession = 0;
            doomPilot = 0;
            doomCmds.setLength(0);
        }
    }

    private JsonObject doomMsg(int uid) {
        JsonObject o = new JsonObject();
        o.addProperty("t", "doom");
        o.addProperty("room", roomId);
        o.addProperty("on", doomOn);
        o.addProperty("url", DOOM_URL);
        int s = doomSession;
        o.addProperty("s", s);
        if (s != 0) {
            o.addProperty("role", doomPilot == uid ? "pilote" : "spect");
            o.addProperty("ep", doomEpisode);
            o.addProperty("map", doomMap);
            o.addProperty("sk", doomSkill);
            User pu = room == null ? null : room.getUser(doomPilot);
            if (pu != null) o.addProperty("n", pu.getUserInfo().getUsername());
        }
        return o;
    }

    /** L'état de Doom à un joueur (en entrant dans la room), avec les commandes déjà jouées s'il regarde. */
    void envoyerDoom(User u) {
        if (room == null || (!doomOn && doomSession == 0)) return;
        int uid = u.getUserInfo().getId();
        plugin.sendRaw(u, doomMsg(uid).toString());
        String hist;
        int s;
        synchronized (doomCmds) {
            s = doomSession;
            hist = s != 0 && doomPilot != uid ? doomCmds.toString() : "";
        }
        for (int i = 0; i < hist.length(); i += 14_000) {
            JsonObject o = new JsonObject();
            o.addProperty("t", "dmc");
            o.addProperty("room", roomId);
            o.addProperty("s", s);
            o.addProperty("i", i / 10);
            o.addProperty("c", hist.substring(i, Math.min(hist.length(), i + 14_000)));
            plugin.sendRaw(u, o.toString());
        }
    }

    void envoyerDoomTous() {
        if (room == null) return;
        for (User u : room.getCurrentUsers().values()) plugin.sendRaw(u, doomMsg(u.getUserInfo().getId()).toString());
    }

    /** Les commandes du joueur aux commandes (vérifiées : c'est bien lui, dans l'ordre, pas plus vite que le jeu). */
    void onDoomCmds(User u, int s, int i, String c) {
        if (room == null || c == null || !DOOM_HEX.matcher(c).matches()) return;
        int uid = u.getUserInfo().getId();
        String out;
        int at;
        boolean trop = false;
        synchronized (doomCmds) {
            if (s == 0 || s != doomSession || uid != doomPilot) return;
            int have = doomCmds.length() / 10;
            if (i > have || i < 0) return;                   // un trou : on attend la suite
            int skip = have - i;                              // déjà reçues (renvoi)
            if (skip * 10 >= c.length()) return;
            out = c.substring(skip * 10);
            at = have;
            int n = out.length() / 10;
            long permis = (System.currentTimeMillis() - doomStart) * 35 / 1000 + 175;
            if (have + n > DOOM_MAX_TICS || have + n > permis) trop = true;
            else doomCmds.append(out);
        }
        if (trop) {
            plugin.log(roomId, "warn", "Doom : partie arrêtée (trop longue ou commandes trop rapides) pour " + u.getUserInfo().getUsername());
            finDoom();
            envoyerDoomTous();
            if (hasHandler(Kind.QUITTE3D)) fire(Kind.QUITTE3D, u, Map.of(), null);
            return;
        }
        JsonObject o = new JsonObject();
        o.addProperty("t", "dmc");
        o.addProperty("room", roomId);
        o.addProperty("s", s);
        o.addProperty("i", at);
        o.addProperty("c", out);
        String msg = o.toString();
        for (User v : room.getCurrentUsers().values()) if (v.getUserInfo().getId() != uid) plugin.sendRaw(v, msg);
    }

    /** La télé de DOOM (ecran3d), null : pas de télé. */
    volatile JsonObject screen3d;
    /** Mode test : les joueurs « assis ». */
    final Set<Integer> testAssis = ConcurrentHashMap.newKeySet();

    // --- la fresque collective : un furni devient une toile de pixels où chacun peint -----------------------------
    /** les toiles allumées par le script : furni → toile */
    final ConcurrentHashMap<Integer, Fresque.F> fresques = new ConcurrentHashMap<>();
    /** les toiles déjà lues pendant ce lancement (allumées ou non) */
    private final ConcurrentHashMap<Integer, Fresque.F> fresquesVues = new ConcurrentHashMap<>();
    private final List<int[]> fqAEnvoyer = new ArrayList<>();
    private boolean fqEnvoiPrevu;

    private Fresque.F toile(Object t, String cmd, int line) {
        if (t instanceof List<?> l) t = l.isEmpty() ? null : l.get(0);
        if (!(t instanceof Furni f)) throw new ScriptError(line, cmd + " : la toile est un furni (ex. #toile ou furnis(\"ads_mtv_bigtv\")[1]), pas " + typeName(t));
        Fresque.F fr = fresques.get(f.id());
        if (fr == null) throw new ScriptError(line, cmd + " : ce furni n'est pas une fresque (d'abord : fresque " + "furni, {largeur: 64, hauteur: 40})");
        return fr;
    }

    /** 1 à 16, ou le nom d'une couleur de la palette (« rouge »), ou son code (« #e53935 ») → 0 à 15 */
    static int couleurFresque(Object v, int line) {
        if (v instanceof String s) {
            String k = Lexer.fold(s.trim().toLowerCase(Locale.ROOT)).replace('_', ' ');
            for (int i = 0; i < 16; i++) if (Fresque.NOMS[i].equals(k) || Fresque.PALETTE[i].equals(k)) return i;
            throw new ScriptError(line, "couleur de fresque inconnue « " + s + " » (" + String.join(", ", Fresque.NOMS) + ", ou 1 à 16)");
        }
        double d = num(v, line);
        if (d != Math.floor(d) || d < 1 || d > 16) throw new ScriptError(line, "couleur de fresque : de 1 à 16 (ou un nom : rouge, bleu…)");
        return (int) d - 1;
    }

    private int coordFresque(Object v, int max, String quoi, int line) {
        double d = num(v, line);
        if (d != Math.floor(d) || d < 0 || d >= max) throw new ScriptError(line, quoi + " : de 0 à " + (max - 1) + ", pas " + text(d));
        return (int) d;
    }

    private void fresqueCommand(String name, List<Object> a, int line) {
        switch (name) {
            case "fresque" -> {
                if (a.size() < 2)
                    throw new ScriptError(line, "fresque furni, {largeur: 64, hauteur: 40, delai: 15, haut: 0.1, droite: 0.1, bas: 0.1, gauche: 0.1}  ou  fresque furni, rien");
                Object t = a.get(0);
                if (t instanceof List<?> l) t = l.isEmpty() ? null : l.get(0);
                if (!(t instanceof Furni f)) throw new ScriptError(line, "fresque : la toile est un furni, pas " + typeName(t));
                if (placed.containsKey(f.id()))
                    throw new ScriptError(line, "fresque : la toile doit être un vrai furni de la room, pas un furni posé par le script");
                Object d = a.get(1);
                if (d == null || Boolean.FALSE.equals(d)) {
                    if (fresques.remove(f.id()) != null) envoyerFresques();
                    return;
                }
                if (!(d instanceof Values.Dict r)) throw new ScriptError(line, "fresque : les réglages sont un dictionnaire, ex. {largeur: 64, hauteur: 40}");
                int w = (int) num(r.get("largeur") == null ? 64.0 : r.get("largeur"), line);
                int h = (int) num(r.get("hauteur") == null ? 40.0 : r.get("hauteur"), line);
                if (w < 4 || h < 4 || w > Fresque.MAX_COTE || h > Fresque.MAX_COTE)
                    throw new ScriptError(line, "fresque : largeur et hauteur de 4 à " + Fresque.MAX_COTE + " pixels");
                String cle = "10:" + f.id(), pente = "";
                if (room != null) {
                    UserItem it = room.getUserItem(f.id());
                    if (it == null) throw new ScriptError(line, "fresque : ce furni n'est pas (ou plus) dans la room");
                    if (it.getBaseItem().getType() == polaris.hotel.items.FurnitureType.WALL) {
                        cle = "20:" + f.id();
                        String wp = it.getWallPosition();
                        pente = wp != null && wp.trim().endsWith("r") ? "d" : "g";
                    }
                }
                Object pv = r.get("pente");
                if (pv != null) {
                    String ps = Lexer.fold(text(pv));
                    pente = ps.startsWith("g") ? "g" : ps.startsWith("d") ? "d" : "";
                }
                Fresque.F fr = fresques.get(f.id());
                if (fr == null) fr = fresquesVues.get(f.id());
                if (fr == null && fresques.size() >= Fresque.MAX_PAR_ROOM)
                    throw new ScriptError(line, "fresque : " + Fresque.MAX_PAR_ROOM + " toiles par room au plus");
                if (fr == null) {
                    // lue en base une seule fois par lancement du script
                    fr = plugin != null && room != null ? plugin.fresque().charger(f.id(), Fresque.MAX_COTE, Fresque.MAX_COTE) : new Fresque.F(f.id(), w, h);
                    fresquesVues.put(f.id(), fr);
                }
                if (fr.w != w || fr.h != h) {
                    fr = fr.recadrer(w, h);
                    fresquesVues.put(f.id(), fr);
                }
                fr.cle = cle;
                fr.pente = pente;
                if (r.get("delai") != null) fr.delai = (int) clamp(num(r.get("delai"), line), 1, 3600);   // 1 s au moins par joueur
                String[] noms = {"haut", "droite", "bas", "gauche"};
                double[] m = fr.marges.clone();
                for (int i = 0; i < 4; i++) if (r.get(noms[i]) != null) m[i] = clamp(num(r.get(noms[i]), line), 0, 0.45);
                fr.marges = m;
                fresques.put(f.id(), fr);
                envoyerFresques();
            }
            case "peindre" -> {
                if (a.size() < 4) throw new ScriptError(line, "peindre toile, x, y, couleur  (x et y à partir de 0 ; couleur : 1 à 16 ou \"rouge\"…)");
                Fresque.F fr = toile(a.get(0), "peindre", line);
                int x = coordFresque(a.get(1), fr.w, "peindre : x", line), y = coordFresque(a.get(2), fr.h, "peindre : y", line);
                int c = couleurFresque(a.get(3), line);
                if (fr.couleur(x, y) == c) return;
                if (fr.logNom.size() >= Fresque.MAX_PIXELS)
                    throw new ScriptError(line, "peindre : la fresque est pleine (" + Fresque.MAX_PIXELS + " pixels posés) : fresque_effacer toile");
                fr.poser(x, y, c, "script");
                if (plugin == null || room == null) return;
                rythmePeindre();
                plugin.fresque().ecrire(fr, x, y, c, 0, "script");
                synchronized (fqAEnvoyer) {
                    fqAEnvoyer.add(new int[] {fr.item, x, y, c});
                    if (fqEnvoiPrevu) return;
                    fqEnvoiPrevu = true;
                }
                // les pixels d'un script partent groupés (toutes les 80 ms), pas un message par pixel
                plugin.scheduler().schedule(this::envoyerPixels, 80, java.util.concurrent.TimeUnit.MILLISECONDS);
            }
            case "fresque_effacer" -> {
                Fresque.F fr = toile(a.get(0), "fresque_effacer", line);
                String qui = null;
                if (a.size() > 1 && a.get(1) != null) qui = a.get(1) instanceof Player p ? p.name() : text(a.get(1));
                fr.retirer(qui);
                if (plugin != null && room != null) plugin.fresque().effacer(fr, qui);
                envoyerFresques();
            }
            default -> throw new ScriptError(line, "commande inconnue " + name);
        }
    }

    private void envoyerPixels() {
        List<int[]> l;
        synchronized (fqAEnvoyer) {
            l = new ArrayList<>(fqAEnvoyer);
            fqAEnvoyer.clear();
            fqEnvoiPrevu = false;
        }
        if (!running || room == null) return;
        if (l.size() > 40) {
            envoyerFresques();
            return;
        }
        for (int[] p : l) {
            Fresque.F fr = fresques.get(p[0]);
            if (fr != null) plugin.broadcastRaw(this, Fresque.pixelMsg(roomId, fr, p[1], p[2], p[3]));
        }
    }

    /** l'état des toiles part au plus toutes les 100 ms, quel que soit le nombre de « fresque » du script */
    private boolean fqEtatPrevu;

    void envoyerFresques() {
        if (plugin == null || room == null) return;
        synchronized (fqAEnvoyer) {
            if (fqEtatPrevu) return;
            fqEtatPrevu = true;
        }
        plugin.scheduler().schedule(() -> {
            synchronized (fqAEnvoyer) {
                fqEtatPrevu = false;
            }
            if (running) plugin.broadcastRaw(this, Fresque.etat(roomId, fresques.values()));
        }, 100, java.util.concurrent.TimeUnit.MILLISECONDS);
    }

    // « peindre » : 2000 pixels par seconde au plus pour la room (au-delà, le fil attend la seconde suivante)
    private long peintWindow;
    private int peintUsed;

    private void rythmePeindre() {
        long wait;
        synchronized (fqAEnvoyer) {
            long now = System.currentTimeMillis();
            if (now - peintWindow >= 1000) {
                peintWindow = now;
                peintUsed = 0;
            }
            wait = ++peintUsed > 2000 ? peintWindow + 1000 - now : 0;
        }
        if (wait > 0) {
            try {
                Thread.sleep(wait);
            } catch (InterruptedException e) {
                throw new StopSignal();
            }
            if (!running) throw new StopSignal();
        }
    }

    /** la toile vue par un joueur qui arrive */
    void envoyerFresques(User u) {
        if (plugin == null || room == null || fresques.isEmpty()) return;
        plugin.sendRaw(u, Fresque.etat(roomId, fresques.values()).toString());
    }

    /** couleur_pixel(toile, x, y) → la couleur, de 1 à 16 */
    double pixel(Object t, Object x, Object y, int line) {
        Fresque.F fr = toile(t, "couleur_pixel", line);
        return fr.couleur(coordFresque(x, fr.w, "couleur_pixel : x", line), coordFresque(y, fr.h, "couleur_pixel : y", line)) + 1;
    }

    /** un joueur vient de poser un pixel */
    void onPeint(User u, int item, int x, int y, int c) {
        if (!hasHandler(Kind.PEINT)) return;
        Map<String, Object> b = new HashMap<>();
        b.put("cible", new Furni(item));
        b.put("pixel_x", (double) x);
        b.put("pixel_y", (double) y);
        b.put("pixel_couleur", (double) (c + 1));
        fire(Kind.PEINT, u, b, null);
    }

    // --- costumes : un autre look pour un joueur, le temps du script, dans cette room seulement ---------------
    /** joueur → le look du costume qu'il porte (jamais écrit sur son compte) */
    final ConcurrentHashMap<Integer, String> costumes = new ConcurrentHashMap<>();
    static final java.util.regex.Pattern LOOK = java.util.regex.Pattern.compile(
            "[a-z]{2}-\\d{1,6}(-\\d{1,6}){0,3}(\\.[a-z]{2}-\\d{1,6}(-\\d{1,6}){0,3}){0,24}");

    static boolean validLook(String look) {
        return look.length() <= 400 && LOOK.matcher(look).matches();
    }

    private void costumeCommand(List<Object> a, Ctx c, int line) {
        List<Object> ts = targets(a, 1, c, "costume", line, room != null);
        if (a.isEmpty()) throw new ScriptError(line, "costume j, \"look\"  (ex. costume moi, autre.look)  ou  costume j, rien");
        Object v = a.get(0);
        String look = null;
        if (v != null) {
            look = (v instanceof Player || v instanceof Npc) ? lookOf(v, line) : text(v).trim();
            if (look == null || !validLook(look))
                throw new ScriptError(line, "costume : look invalide (forme « hd-180-1.ch-215-110.lg-275-110 », ou le .look d'un joueur ou d'un bot)");
        }
        for (Object t : ts) {
            if (!(t instanceof Player p)) continue;
            if (room == null) {
                if (look == null) costumes.remove(p.id());
                else costumes.put(p.id(), look);
                continue;
            }
            User u = room.getUser(p.id());
            if (u == null || u.getRoomUnit() == null) continue;
            if (!allowUi()) break;
            if (look == null) {
                if (costumes.remove(p.id()) != null)
                    room.sendComposer(new polaris.messages.outgoing.rooms.users.RoomUserDataComposer(u).compose());
            } else {
                costumes.put(p.id(), look);
                room.sendComposer(new CostumeComposer(u, look).compose());
            }
        }
    }

    /** Un joueur arrive : il voit les costumes de ceux qui en portent. */
    void sendCostumes(User newcomer) {
        if (room == null || costumes.isEmpty() || newcomer.getClient() == null) return;
        for (Map.Entry<Integer, String> e : costumes.entrySet()) {
            User u = room.getUser(e.getKey());
            if (u == null || u.getRoomUnit() == null) continue;
            newcomer.getClient().sendResponse(new CostumeComposer(u, e.getValue()).compose());
        }
    }

    /** Le script s'arrête : chacun retrouve son vrai look. */
    private void restoreCostumes() {
        if (room == null) return;
        for (Integer id : new ArrayList<>(costumes.keySet())) {
            costumes.remove(id);
            User u = room.getUser(id);
            if (u != null && u.getRoomUnit() != null)
                room.sendComposer(new polaris.messages.outgoing.rooms.users.RoomUserDataComposer(u).compose());
        }
    }

    // --- sprites : des images que le client dessine sur les cases --------------------------------------
    static final int MAX_SPRITES = 500;
    private static final AtomicInteger NEXT_SPRITE = new AtomicInteger(1);

    static final class Spr {
        final int id;
        volatile JsonObject img;
        volatile String emoji;
        volatile Object imageValue;
        volatile double size = 1, h, z, dur;
        volatile int x, y;
        volatile boolean visible = true, click;
        volatile Set<Integer> pour;
        volatile Object pourValue;

        Spr(int id) {
            this.id = id;
        }
    }

    private final ConcurrentHashMap<Integer, Spr> sprites = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<Integer, ConcurrentHashMap<String, Object>> spriteVars = new ConcurrentHashMap<>();
    private final Set<Integer> spriteDirty = ConcurrentHashMap.newKeySet();
    private final Set<Integer> spriteGone = ConcurrentHashMap.newKeySet();
    private final AtomicBoolean spriteFlushQueued = new AtomicBoolean();
    /** joueur → les sprites qu'il a reçus (un sprite caché à un joueur ne lui est jamais envoyé) */
    private final ConcurrentHashMap<Integer, Set<Integer>> spriteSent = new ConcurrentHashMap<>();
    private final Object spriteLock = new Object();

    private static boolean allSprites(Object o) {
        if (o instanceof Sprite) return true;
        if (o instanceof List<?> l) {
            List<Object> s = snapshot(l);
            return !s.isEmpty() && s.stream().allMatch(x -> x instanceof Sprite);
        }
        return false;
    }

    private void setSpriteImage(Spr s, Object image, int line) {
        JsonObject ref = mediaRef("img", image, line);
        String e = ref == null ? clipTo(text(image).trim(), 16) : null;
        if (ref == null && e.isEmpty()) throw new ScriptError(line, "sprite : quelle image ? (\"img:nom\", un emoji comme \"🌲\", ou https://…)");
        s.img = ref;
        s.emoji = e;
        s.imageValue = image;
    }

    private double tileZ(int x, int y) {
        if (room == null) return 0;
        RoomTile rt = room.getLayout().getTile((short) x, (short) y);
        return rt == null ? 0 : room.getTopHeightAt(x, y);
    }

    Sprite spawnSprite(Object image, Tile t, double size, int line) {
        if (t == null) throw new ScriptError(line, "sprite : sur quelle case ?");
        if (sprites.size() >= MAX_SPRITES) throw new ScriptError(line, "trop de sprites (" + MAX_SPRITES + " au plus) : supprime ceux qui ne servent plus");
        Spr s = new Spr(NEXT_SPRITE.getAndIncrement());
        setSpriteImage(s, image, line);
        s.size = clamp(size, 0.2, 4);
        s.x = t.x();
        s.y = t.y();
        s.z = tileZ(t.x(), t.y());
        sprites.put(s.id, s);
        spriteChanged(s.id);
        return new Sprite(s.id);
    }

    List<Object> spriteList() {
        List<Integer> ids = new ArrayList<>(sprites.keySet());
        Collections.sort(ids);
        List<Object> out = newList();
        for (int id : ids) out.add(new Sprite(id));
        return out;
    }

    private Object spriteProp(Sprite sp, String name) {
        Spr s = sprites.get(sp.id());
        switch (name) {
            case "id" -> {
                return (double) sp.id();
            }
            case "present", "existe", "la" -> {
                return s != null;
            }
            default -> {}
        }
        if (s == null) {
            Map<String, Object> vars = spriteVars.get(sp.id());
            Object v = vars == null ? null : vars.get(name);
            return v == NIL ? null : v;
        }
        return switch (name) {
            case "x" -> (double) s.x;
            case "y" -> (double) s.y;
            case "case" -> new Tile(s.x, s.y);
            case "image" -> s.imageValue;
            case "taille" -> s.size;
            case "hauteur" -> s.h;
            case "visible" -> s.visible;
            case "cliquable" -> s.click;
            case "pour" -> s.pourValue;
            default -> {
                Map<String, Object> vars = spriteVars.get(sp.id());
                Object v = vars == null ? null : vars.get(name);
                yield v == NIL ? null : v;
            }
        };
    }

    private void setSpriteProp(Sprite sp, String name, Object value, int line) {
        if (Set.of("id", "x", "y", "case", "present", "existe", "la").contains(name))
            throw new ScriptError(line, "« " + name + " » d'un sprite ne se change pas (pour le bouger : deplacer s, case(x, y))");
        Spr s = sprites.get(sp.id());
        if (Set.of("image", "taille", "hauteur", "visible", "cliquable", "pour").contains(name)) {
            if (s == null) throw new ScriptError(line, "ce sprite a été supprimé");
            switch (name) {
                case "image" -> setSpriteImage(s, value, line);
                case "taille" -> s.size = clamp(num(value, line), 0.2, 4);
                case "hauteur" -> s.h = clamp(num(value, line), -5, 20);
                case "visible" -> s.visible = truthy(value);
                case "cliquable" -> s.click = truthy(value);
                default -> {
                    if (value == null) {
                        s.pour = null;
                    } else {
                        Set<Integer> ids = new HashSet<>();
                        for (Object o : flatten(value)) {
                            if (!(o instanceof Player p)) throw new ScriptError(line, "s.pour : un joueur ou une liste de joueurs (rien : tout le monde)");
                            ids.add(p.id());
                        }
                        s.pour = Collections.unmodifiableSet(ids);
                    }
                    s.pourValue = value;
                }
            }
            s.dur = 0;
            spriteChanged(s.id);
            return;
        }
        spriteVars.computeIfAbsent(sp.id(), k -> new ConcurrentHashMap<>()).put(name, value == null ? NIL : value);
    }

    private void removeSprite(int id) {
        if (sprites.remove(id) == null) return;
        if (lights.remove("-1:" + id) != null) overlayChanged();
        spriteVars.remove(id);
        spriteGone.add(id);
        boolean had = bars.remove("b:-1:" + id) != null;
        had |= bars.remove("l:-1:" + id) != null;
        if (had) overlayChanged();
        spriteChanged(id);
    }

    private void spriteCommand(String name, List<Object> a, int line) {
        if (name.equals("supprimer")) {
            for (Object o : flatten(a.get(0))) if (o instanceof Sprite sp) removeSprite(sp.id());
            return;
        }
        // deplacer s, case(x, y) [, secondes]  ou  deplacer s, x, y [, secondes]
        if (a.size() < 2) throw new ScriptError(line, "deplacer s, case(x, y) [, secondes]");
        Tile t;
        double dur;
        if (a.get(1) instanceof Double && a.size() >= 3) {
            t = new Tile((int) num(a.get(1), line), (int) num(a.get(2), line));
            dur = a.size() > 3 ? num(a.get(3), line) : 0.25;
        } else {
            t = tileOf(a.get(1), line);
            dur = a.size() > 2 ? num(a.get(2), line) : 0.25;
        }
        if (t == null) return;
        for (Object o : flatten(a.get(0))) {
            if (!(o instanceof Sprite sp)) continue;
            Spr s = sprites.get(sp.id());
            if (s == null) continue;
            s.x = t.x();
            s.y = t.y();
            s.z = tileZ(t.x(), t.y());
            s.dur = clamp(dur, 0, 30);
            spriteChanged(s.id);
        }
    }

    private void spriteChanged(int id) {
        if (room == null) return;
        spriteDirty.add(id);
        if (spriteFlushQueued.compareAndSet(false, true)) {
            plugin.scheduler().schedule(() -> {
                spriteFlushQueued.set(false);
                try {
                    flushSprites();
                } catch (RuntimeException e) {
                    plugin.log(roomId, "warn", "sprites : " + e);
                }
            }, 50, TimeUnit.MILLISECONDS);
        }
    }

    private static boolean visibleTo(Spr s, int uid) {
        Set<Integer> p = s.pour;
        return s.visible && (p == null || p.contains(uid));
    }

    private static JsonObject spriteJson(Spr s, boolean withMove) {
        JsonObject j = new JsonObject();
        j.addProperty("i", s.id);
        j.addProperty("x", s.x);
        j.addProperty("y", s.y);
        j.addProperty("z", s.z + s.h);
        j.addProperty("s", s.size);
        if (s.img != null) j.add("img", s.img);
        else j.addProperty("e", s.emoji);
        if (s.click) j.addProperty("c", 1);
        if (withMove && s.dur > 0) j.addProperty("d", s.dur);
        return j;
    }

    private void sendSprites(User u, JsonArray up, JsonArray del, boolean reset) {
        // en plusieurs messages si besoin (16 000 caractères par message)
        JsonArray part = new JsonArray();
        int len = 0;
        boolean first = true;
        List<JsonArray> parts = new ArrayList<>();
        for (var e : up) {
            String s = e.toString();
            if (len + s.length() > 12_000 && part.size() > 0) {
                parts.add(part);
                part = new JsonArray();
                len = 0;
            }
            part.add(e);
            len += s.length() + 1;
        }
        if (part.size() > 0 || parts.isEmpty()) parts.add(part);
        for (JsonArray p : parts) {
            JsonObject o = new JsonObject();
            o.addProperty("t", "spr");
            o.addProperty("room", roomId);
            if (first && reset) o.addProperty("reset", true);
            if (first && del != null && del.size() > 0) o.add("del", del);
            o.add("up", p);
            first = false;
            plugin.sendRaw(u, o.toString());
        }
    }

    private void flushSprites() {
        synchronized (spriteLock) {
            List<Integer> dirty = new ArrayList<>(spriteDirty);
            spriteDirty.removeAll(dirty);
            List<Integer> gone = new ArrayList<>(spriteGone);
            spriteGone.removeAll(gone);
            if (dirty.isEmpty() && gone.isEmpty()) return;
            for (User u : room.getCurrentUsers().values()) {
                int uid = u.getUserInfo().getId();
                Set<Integer> sent = spriteSent.get(uid);
                if (sent == null) {
                    spriteSnapshot(u); // première fois : l'état complet
                    continue;
                }
                JsonArray up = new JsonArray(), del = new JsonArray();
                for (int id : dirty) {
                    Spr s = sprites.get(id);
                    if (s != null && visibleTo(s, uid)) {
                        up.add(spriteJson(s, true));
                        sent.add(id);
                    } else if (sent.remove(id)) {
                        del.add(id);
                    }
                }
                for (int id : gone) if (sent.remove(id)) del.add(id);
                if (up.size() > 0 || del.size() > 0) sendSprites(u, up, del, false);
            }
        }
    }

    /** L'état complet des sprites pour un joueur qui arrive (ou au lancement du script). */
    void spriteSnapshot(User u) {
        if (room == null) return;
        synchronized (spriteLock) {
            int uid = u.getUserInfo().getId();
            Set<Integer> sent = ConcurrentHashMap.newKeySet();
            JsonArray up = new JsonArray();
            for (Spr s : sprites.values()) {
                if (!visibleTo(s, uid)) continue;
                up.add(spriteJson(s, false));
                sent.add(s.id);
            }
            spriteSent.put(uid, sent);
            sendSprites(u, up, null, true);
        }
    }

    /** les boutons d'un panneau, dans l'ordre de leur numéro (« n ») */
    private static void boutonsDe(com.google.gson.JsonElement e, List<String> out) {
        if (e == null) return;
        if (e.isJsonArray()) {
            for (com.google.gson.JsonElement x : e.getAsJsonArray()) boutonsDe(x, out);
        } else if (e.isJsonObject()) {
            JsonObject o = e.getAsJsonObject();
            if (o.has("n") && o.get("n").isJsonPrimitive()) {
                int n = o.get("n").getAsInt();
                while (out.size() < n) out.add("");
                out.set(n - 1, o.has("l") ? o.get("l").getAsString() : "");
            }
            for (String k : o.keySet()) if (!k.equals("n") && !k.equals("l")) boutonsDe(o.get(k), out);
        }
    }

    void forgetPlayer(int uid) {
        choixOuverts.remove(uid);
        costumes.remove(uid);
        if (doomSession != 0 && doomPilot == uid) {
            finDoom();
            envoyerDoomTous();
        }
        spriteSent.remove(uid);
        lastTileClick.remove(uid);
        lastSpriteClick.remove(uid);
    }

    private final ConcurrentHashMap<Integer, Long> lastSpriteClick = new ConcurrentHashMap<>();

    /** Un clic sur un sprite cliquable que ce joueur voit. */
    void onClickSprite(User u, int id) {
        int uid = u.getUserInfo().getId();
        long now = System.currentTimeMillis();
        Long last = lastSpriteClick.get(uid);
        if (last != null && now - last < 100) return;
        lastSpriteClick.put(uid, now);
        Spr s = sprites.get(id);
        if (s == null || !s.click || !visibleTo(s, uid) || !hasHandler(Kind.CLIQUE)) return;
        Sprite target = new Sprite(id);
        fire(Kind.CLIQUE, u, Map.of("cible", target), (h, c) -> matchesUnit(eval(h.arg(), c), target) ? target : null);
    }

    // --- clic sur une case du sol ------------------------------------------------------------------------
    private volatile boolean walkBlockedAll;
    private final Set<Integer> walkBlocked = ConcurrentHashMap.newKeySet();
    private final Set<Integer> walkAllowed = ConcurrentHashMap.newKeySet();
    private final ConcurrentHashMap<Integer, Long> lastTileClick = new ConcurrentHashMap<>();

    /** Un joueur clique sur une case (le client demande d'y marcher) ; true : on l'empêche de marcher. */
    boolean onClickTile(User u, int x, int y) {
        if (!running) return false;
        int uid = u.getUserInfo().getId();
        boolean block = !walkAllowed.contains(uid) && (walkBlockedAll || walkBlocked.contains(uid));
        if (x < 0 || y < 0 || x > 255 || y > 255 || room.getLayout().getTile((short) x, (short) y) == null) return block;
        if (!hasHandler(Kind.CLIQUE_CASE)) return block;
        long now = System.currentTimeMillis();
        Long last = lastTileClick.get(uid);
        if (last != null && now - last < 80) return block;
        lastTileClick.put(uid, now);
        fire(Kind.CLIQUE_CASE, u, Map.of("cible", new Tile(x, y)), null);
        return block;
    }

    // --- données gardées (sauver / charger / classement) -------------------------------------------------
    private final Store testStore = new Store(null);

    private Store store() {
        return room == null || plugin == null ? testStore : plugin.store();
    }

    void save(Player p, String k, Object v, int line) {
        store().save(roomId, p == null ? 0 : p.id(), p == null ? null : p.name(), k, v, line);
    }

    Object load(Player p, String k, int line) {
        return store().load(roomId, p == null ? 0 : p.id(), k, line);
    }

    List<Object> ranking(String k, int n, boolean asc, int line) {
        return store().ranking(roomId, k, n, asc, line);
    }

    // --- interface : panneaux, voile, flash, secousse, bannière, son, musique -------------------------
    /** Les joueurs visés si le premier argument en est un (ou une liste) ; null : toute la room. */
    private List<Object> optTargets(List<Object> a, int restMin) {
        if (a.size() > restMin && !a.isEmpty()) {
            Object first = a.get(0);
            if (first instanceof Player || first instanceof Npc) {
                a.remove(0);
                return List.of(first);
            }
            if (first instanceof List<?> l && snapshot(l).stream().allMatch(o -> o instanceof Player || o instanceof Npc)) {
                a.remove(0);
                return snapshot(l);
            }
        }
        return null;
    }

    static String color(Object v) {
        if (v == null) return null;
        String s = text(v).trim();
        return s.matches("#[0-9a-fA-F]{3,8}|[a-zA-Z]{3,20}") ? s : null;
    }

    private static String clipTo(String s, int n) {
        return s.length() > n ? s.substring(0, n) : s;
    }

    private static double clamp(double v, double lo, double hi) {
        return Double.isNaN(v) ? lo : Math.max(lo, Math.min(hi, v));
    }

    /** Le look d'un joueur ou d'un bot (pour avatar(…)). */
    String lookOf(Object o, int line) {
        if (o instanceof Player p) {
            if (room == null) return "hd-180-1";
            User u = room.getUser(p.id());
            return u == null ? "" : u.getUserInfo().getLook();
        }
        if (o instanceof Npc n) {
            Bot b = bots.get(n.id());
            return b == null ? (room == null ? "hd-180-1" : "") : b.getFigure();
        }
        if (o instanceof String s) return s;
        throw new ScriptError(line, "avatar : un joueur, un bot ou un look (\"hd-180-1.ch-215-110…\"), pas " + typeName(o));
    }

    /** existe_media("img:nom") : l'image ou le son est-il dans la bibliothèque ? */
    boolean mediaExists(String ref) {
        if (plugin == null || plugin.media() == null) return false;
        return plugin.media().meta(ref.trim().toLowerCase(Locale.ROOT)) != null;
    }

    /** Une image ou un son pour le client : {m: clé, h: empreinte} ; null si ce n'est pas un média (du texte, un emoji). */
    JsonObject mediaRef(String kind, Object v, int line) {
        if (v == null) return null;
        String s = text(v).trim();
        String low = s.toLowerCase(Locale.ROOT);
        String what = kind.equals("img") ? "image" : "son";
        String other = kind.equals("img") ? "son:" : "img:";
        if (low.startsWith(other)) throw new ScriptError(line, "« " + s + " » n'est pas " + (kind.equals("img") ? "une image" : "un son"));
        JsonObject o = new JsonObject();
        if (low.startsWith(kind + ":")) {
            if (!Media.NAME.matcher(low.substring(4)).matches())
                throw new ScriptError(line, what + " « " + s + " » : nom invalide (lettres, chiffres et _)");
            o.addProperty("m", low);
            if (plugin == null || plugin.media() == null) return o; // mode test
            Media.Meta m = plugin.media().meta(low);
            if (m == null)
                throw new ScriptError(line, what + " « " + low + " » introuvable dans la bibliothèque (« :script media » pour la liste)");
            o.addProperty("h", m.hash());
            return o;
        }
        if (low.startsWith("https://") || low.startsWith("http://")) {
            if (owner != null && !plugin.policy().rankAllows(owner.rank(), Policy.MEDIA_PERMISSION))
                throw new ScriptError(line, "les " + what + "s par adresse sont réservé(e)s aux rangs qui ont la permission "
                        + Policy.MEDIA_PERMISSION + " : utilise la bibliothèque (« " + kind + ":nom », « :script media » pour la liste)");
            String why = Media.checkUrl(s);
            if (why != null) throw new ScriptError(line, what + " « " + clipTo(s, 80) + " » : " + why);
            String key = Media.urlKey(kind, s);
            o.addProperty("m", key);
            if (plugin == null || plugin.media() == null || room == null) return o;
            mediaKeys.add(key);
            plugin.media().remember(key, s);
            Media.Meta m = plugin.media().meta(key);
            if (m != null) o.addProperty("h", m.hash());
            else plugin.media().prefetch(key, kind, s, err -> plugin.log(roomId, "err", what + " " + clipTo(s, 80) + " : " + err));
            return o;
        }
        if (kind.equals("son") && low.startsWith("kit:")) {
            String k = low.substring(4);
            if (!KIT_SONS.contains(k)) throw new ScriptError(line, "son : « " + s + " » n'existe pas dans le kit (" + String.join(", ", new java.util.TreeSet<>(KIT_SONS)) + ")");
            o.addProperty("k", k);
            return o;
        }
        if (kind.equals("son")) throw new ScriptError(line, "son : « son:nom » (bibliothèque), « kit:tir » (sons intégrés) ou une adresse https://…");
        return null;
    }

    private static final Set<String> SIZES = Set.of("petit", "normal", "grand", "titre");

    private JsonObject uiItem(Object o, int depth, int[] count, int line) {
        if (o == null) return null;
        if (++count[1] > 80) throw new ScriptError(line, "panneau : 80 éléments au plus");
        if (depth > 4) throw new ScriptError(line, "panneau : trop d'éléments les uns dans les autres");
        JsonObject j = new JsonObject();
        if (o instanceof List<?> l) {
            j.addProperty("k", "rangee");
            j.add("items", uiItems(snapshot(l), depth + 1, count, line));
            return j;
        }
        if (!(o instanceof Values.Ui u)) {
            j.addProperty("k", "ligne");
            j.addProperty("t", clipTo(text(o), 400));
            return j;
        }
        List<Object> a = u.args();
        Object a1 = a.size() > 1 ? a.get(1) : null, a2 = a.size() > 2 ? a.get(2) : null, a3 = a.size() > 3 ? a.get(3) : null;
        j.addProperty("k", u.kind());
        switch (u.kind()) {
            case "carte" -> {
                j.addProperty("t", clipTo(text(a.get(0)), 60));
                JsonObject img = mediaRef("img", a1, line);
                if (img != null) j.add("img", img);
                else if (a1 != null && !text(a1).isBlank()) j.addProperty("e", clipTo(text(a1), 16));
                if (a2 != null) j.addProperty("d", clipTo(text(a2), 300));
                String col = color(a3);
                if (col != null) j.addProperty("c", col);
            }
            case "image" -> {
                JsonObject img = mediaRef("img", a.get(0), line);
                if (img != null) j.add("img", img);
                else j.addProperty("e", clipTo(text(a.get(0)), 16));
                if (a1 != null) j.addProperty("w", (int) clamp(num(a1, line), 16, 512));
            }
            case "ligne" -> {
                j.addProperty("t", clipTo(text(a.get(0)), 400));
                if (a1 instanceof Double d) j.addProperty("px", (int) clamp(d, 9, 40));
                else if (a1 != null) {
                    String sz = text(a1).toLowerCase(Locale.ROOT);
                    if (!SIZES.contains(sz)) throw new ScriptError(line, "ligne : taille « " + sz + " » inconnue (petit, normal, grand, titre ou un nombre)");
                    j.addProperty("s", sz);
                }
                String col = color(a2);
                if (col != null) j.addProperty("c", col);
            }
            case "bouton" -> {
                j.addProperty("n", ++count[0]);
                Object inner = a.get(0);
                if (inner instanceof Values.Ui iu) {
                    if (iu.kind().equals("bouton")) throw new ScriptError(line, "bouton : pas de bouton dans un bouton");
                    j.add("in", uiItem(iu, depth + 1, count, line));
                    j.addProperty("l", iu.args().isEmpty() ? "" : clipTo(text(iu.args().get(0)), 80));
                } else {
                    j.addProperty("t", clipTo(text(inner), 80));
                    j.addProperty("l", clipTo(text(inner), 80));
                }
                String col = color(a1);
                if (col != null) j.addProperty("c", col);
            }
            case "rangee" -> j.add("items", uiItems(a, depth + 1, count, line));
            case "jauge" -> {
                j.addProperty("v", num(a.get(0), line));
                j.addProperty("m", num(a1, line));
                if (a2 != null) j.addProperty("t", clipTo(text(a2), 60));
                String col = color(a3);
                if (col != null) j.addProperty("c", col);
            }
            case "minuteur" -> {
                j.addProperty("s", clamp(num(a.get(0), line), 0, 3600));
                if (a1 != null) j.addProperty("t", clipTo(text(a1), 60));
            }
            case "avatar" -> {
                String f = text(a.get(0)).trim();
                if (!f.matches("[A-Za-z0-9.\\-]{0,500}")) throw new ScriptError(line, "avatar : look invalide");
                j.addProperty("f", f);
                if (a1 != null) j.addProperty("t", clipTo(text(a1), 40));
            }
            default -> throw new ScriptError(line, "élément de panneau inconnu " + u.kind());
        }
        return j;
    }

    private JsonArray uiItems(List<?> items, int depth, int[] count, int line) {
        JsonArray arr = new JsonArray();
        for (Object o : items) {
            JsonObject j = uiItem(o, depth, count, line);
            if (j != null) arr.add(j);
        }
        return arr;
    }

    private static final Set<String> PANEL_OPTS = Set.of("fixe", "large", "etroit", "modal", "retourner", "garder", "haut", "bas");

    private void uiCommand(String name, List<Object> a, Ctx c, int line) {
        boolean test = room == null;
        JsonObject o = new JsonObject();
        o.addProperty("room", roomId);
        List<Object> ts;
        switch (name) {
            case "panneau" -> {
                ts = targets(a, 2, c, name, line, !test);
                if (a.size() < 2) throw new ScriptError(line, "panneau j, \"id\", \"Titre\", [éléments] [, \"options\"]  ou  panneau j, \"id\", rien");
                String id = clipTo(text(a.get(0)).trim(), 40);
                if (id.isEmpty()) throw new ScriptError(line, "panneau : il faut un id (ex. \"role\")");
                o.addProperty("t", "panel");
                o.addProperty("id", id);
                if (a.get(1) == null) {
                    o.addProperty("close", true);
                } else {
                    if (a.size() < 3 || !(a.get(2) instanceof List<?> items))
                        throw new ScriptError(line, "panneau : la liste des éléments manque (ex. panneau j, \"role\", \"Ton rôle\", [carte(\"Loup\", \"🐺\")])");
                    o.addProperty("title", clipTo(text(a.get(1)), 80));
                    int[] count = new int[2];
                    o.add("items", uiItems(snapshot(items), 0, count, line));
                    JsonArray opts = new JsonArray();
                    if (a.size() > 3 && a.get(3) != null) {
                        for (String w : text(a.get(3)).toLowerCase(Locale.ROOT).split("[\\s,]+")) {
                            if (w.isEmpty()) continue;
                            String fw = Lexer.fold(w);
                            if (!PANEL_OPTS.contains(fw))
                                throw new ScriptError(line, "panneau : option « " + w + " » inconnue (" + String.join(", ", new java.util.TreeSet<>(PANEL_OPTS)) + ")");
                            opts.add(fw);
                        }
                    }
                    o.add("opts", opts);
                }
                if (!test) {
                    boolean garder = o.has("opts") && o.getAsJsonArray("opts").toString().contains("\"garder\"");
                    List<String> boutons = new ArrayList<>();
                    if (o.has("items")) boutonsDe(o.get("items"), boutons);
                    for (Object t : ts) {
                        if (!(t instanceof Player p)) continue;
                        if (a.get(1) == null) {
                            ConcurrentHashMap<String, Choix> m = choixOuverts.get(p.id());
                            if (m != null) m.remove(id);
                        } else ouvrirChoix(p.id(), id, boutons, garder);
                    }
                }
                if (test) {
                    testOut.add("panneau " + id + " : " + (a.get(1) == null ? "fermé" : text(a.get(1))));
                    if (testEcho) System.out.println("  [panneau " + id + " " + o + "]");
                    return;
                }
            }
            case "voile" -> {
                ts = optTargets(a, 1);
                o.addProperty("t", "fx2");
                o.addProperty("kind", "voile");
                if (a.isEmpty() || a.get(0) == null) {
                    o.addProperty("off", true);
                    o.addProperty("fade", a.size() > 1 ? clamp(num(a.get(1), line), 0, 10) : 1);
                } else {
                    String col = color(a.get(0));
                    if (col == null) throw new ScriptError(line, "voile \"#couleur\", opacité (0 à 1) [, secondes de fondu]  ou  voile rien");
                    double op = a.size() > 1 ? num(a.get(1), line) : 0.6;
                    if (op > 1) op = op / 100;
                    o.addProperty("c", col);
                    o.addProperty("o", clamp(op, 0, 1));
                    o.addProperty("fade", a.size() > 2 ? clamp(num(a.get(2), line), 0, 10) : 1);
                }
                if (ts == null && !test) {
                    roomVeil = o.has("off") ? null : o;
                }
            }
            case "flash" -> {
                ts = optTargets(a, 0);
                o.addProperty("t", "fx2");
                o.addProperty("kind", "flash");
                String col = a.isEmpty() ? "#ffffff" : color(a.get(0));
                if (col == null) throw new ScriptError(line, "flash [\"#couleur\" [, secondes]]");
                o.addProperty("c", col);
                o.addProperty("d", a.size() > 1 ? clamp(num(a.get(1), line), 0.1, 5) : 0.5);
            }
            case "secouer" -> {
                ts = optTargets(a, 0);
                o.addProperty("t", "fx2");
                o.addProperty("kind", "secouer");
                o.addProperty("f", a.isEmpty() ? 2 : clamp(num(a.get(0), line), 1, 3));
            }
            case "banniere" -> {
                ts = optTargets(a, 1);
                if (a.isEmpty()) throw new ScriptError(line, "banniere \"texte\" [, secondes [, \"#couleur\"]]");
                o.addProperty("t", "fx2");
                o.addProperty("kind", "banniere");
                o.addProperty("x", clipTo(text(a.get(0)), 120));
                o.addProperty("d", a.size() > 1 ? clamp(num(a.get(1), line), 0.5, 30) : 3);
                String col = a.size() > 2 ? color(a.get(2)) : null;
                if (col != null) o.addProperty("c", col);
                if (test) testOut.add("banniere " + text(a.get(0)));
            }
            case "son", "musique" -> {
                ts = optTargets(a, 1);
                if (a.isEmpty()) throw new ScriptError(line, name + " \"son:nom\" [, volume 0 à 100]" + (name.equals("musique") ? "  ou  musique rien" : ""));
                o.addProperty("t", "fx2");
                o.addProperty("kind", name);
                if (a.get(0) == null) {
                    if (name.equals("son")) throw new ScriptError(line, "son : quel son ? (« son:nom »)");
                    o.addProperty("off", true);
                } else {
                    JsonObject ref = mediaRef("son", a.get(0), line);
                    o.add("snd", ref);
                    double v = a.size() > 1 ? num(a.get(1), line) : 100;
                    if (v > 0 && v <= 1 && a.get(1) instanceof Double d && d != Math.rint(d)) v = v * 100;
                    o.addProperty("v", clamp(v, 0, 100) / 100);
                }
                if (name.equals("musique") && ts == null && !test) roomMusic = o.has("off") ? null : o;
            }
            case "particules" -> {
                ts = null;
                if (a.size() < 2) throw new ScriptError(line, "particules CIBLE, \"effet\" [, \"#couleur\" [, nombre [, secondes]]]  (effets : "
                        + String.join(", ", new java.util.TreeSet<>(PARTICULES)) + ")");
                String effet = Lexer.fold(text(a.get(1)).trim());
                if (!PARTICULES.contains(effet))
                    throw new ScriptError(line, "particules : effet « " + text(a.get(1)) + " » inconnu (" + String.join(", ", new java.util.TreeSet<>(PARTICULES)) + ")");
                o.addProperty("t", "fx2");
                o.addProperty("kind", "part");
                o.addProperty("e", effet);
                Object cible = a.get(0);
                if (cible instanceof Tile tl) {
                    o.addProperty("x", tl.x());
                    o.addProperty("y", tl.y());
                    o.addProperty("z", tileZ(tl.x(), tl.y()));
                } else if (cible instanceof Zone z) {
                    Tile tl = tileOf(z, line);
                    o.addProperty("x", tl.x());
                    o.addProperty("y", tl.y());
                    o.addProperty("z", tileZ(tl.x(), tl.y()));
                } else {
                    if (cible == null) return;
                    if (!(cible instanceof Furni || cible instanceof Player || cible instanceof Npc || cible instanceof Sprite))
                        throw new ScriptError(line, "particules : sur une case, un joueur, un bot, un sprite ou un furni, pas " + typeName(cible));
                    if (test) return;
                    String key = barKey(cible, line);
                    if (key == null) return; // parti
                    o.addProperty("k", key);
                }
                String col = a.size() > 2 ? color(a.get(2)) : null;
                if (col != null) o.addProperty("c", col);
                if (a.size() > 3 && a.get(3) != null) o.addProperty("n", (int) clamp(num(a.get(3), line), 1, 200));
                if (a.size() > 4 && a.get(4) != null) o.addProperty("d", clamp(num(a.get(4), line), 0.2, 10));
            }
            case "obscurite" -> {
                // obscurite 0.85 [, "#couleur"]  /  obscurite rien
                if (a.isEmpty() || a.get(0) == null) {
                    if (!test) roomDark = null;
                } else {
                    double v = num(a.get(0), line);
                    if (v > 1) v = v / 100;
                    JsonObject d = new JsonObject();
                    d.addProperty("o", clamp(v, 0, 0.97));
                    String col = a.size() > 1 ? color(a.get(1)) : null;
                    d.addProperty("c", col == null ? "#05060c" : col);
                    if (!test) roomDark = d;
                }
                if (!test) overlayChanged();
                return;
            }
            case "lumiere" -> {
                // lumiere CIBLE, rayon [, "#couleur"]  /  lumiere CIBLE, rien
                if (a.size() < 2) throw new ScriptError(line, "lumiere CIBLE, rayon (en cases) [, \"#couleur\"]  ou  lumiere CIBLE, rien");
                boolean off = a.get(1) == null;
                double r = off ? 0 : clamp(num(a.get(1), line), 0.5, 12);
                String col = a.size() > 2 ? color(a.get(2)) : null;
                for (Object t : flatten(a.get(0))) {
                    if (t == null) continue;
                    String key;
                    JsonObject l = new JsonObject();
                    if (t instanceof Tile tl) {
                        key = "t:" + tl.x() + ":" + tl.y();
                        l.addProperty("x", tl.x());
                        l.addProperty("y", tl.y());
                        l.addProperty("z", tileZ(tl.x(), tl.y()));
                    } else if (t instanceof Furni || t instanceof Player || t instanceof Npc || t instanceof Sprite) {
                        if (test) continue;
                        key = barKey(t, line);
                        if (key == null) continue;
                        l.addProperty("k", key);
                    } else {
                        throw new ScriptError(line, "lumiere : sur une case, un joueur, un bot, un sprite ou un furni, pas " + typeName(t));
                    }
                    if (test) continue;
                    if (off) {
                        lights.remove(key);
                    } else {
                        if (!lights.containsKey(key) && lights.size() >= MAX_LUMIERES)
                            throw new ScriptError(line, "trop de lumières (" + MAX_LUMIERES + " au plus)");
                        l.addProperty("r", r);
                        if (col != null) l.addProperty("c", col);
                        lights.put(key, l);
                    }
                }
                if (!test) overlayChanged();
                return;
            }
            case "meteo" -> {
                ts = null;
                o.addProperty("t", "fx2");
                o.addProperty("kind", "meteo");
                if (a.isEmpty() || a.get(0) == null) {
                    o.addProperty("off", true);
                } else {
                    String m = Lexer.fold(text(a.get(0)).trim());
                    if (!METEOS.contains(m))
                        throw new ScriptError(line, "meteo : « " + text(a.get(0)) + " » inconnue (" + String.join(", ", new java.util.TreeSet<>(METEOS)) + ") ou meteo rien");
                    o.addProperty("e", m);
                    o.addProperty("i", a.size() > 1 ? (int) clamp(num(a.get(1), line), 1, 3) : 2);
                }
                if (!test) {
                    roomWeather = o.has("off") ? null : o;
                    overlayChanged();
                }
                return;
            }
            default -> throw new ScriptError(line, "commande inconnue " + name);
        }
        if (test) return;
        String payload = o.toString();
        if (payload.length() > 15_000)
            throw new ScriptError(line, name + " trop grand (" + payload.length() + " caractères) : moins d'éléments ou des textes plus courts");
        if (ts == null) {
            if (name.equals("voile") || name.equals("musique")) {
                overlayChanged(); // part avec l'overlay : aussi pour ceux qui arrivent plus tard
            } else if (allowUi()) {
                plugin.broadcastRaw(this, o);
            }
            return;
        }
        for (Object t : ts) {
            if (!(t instanceof Player p)) continue;
            if (!allowUi()) break;
            User u = room.getUser(p.id());
            if (u != null) plugin.sendRaw(u, payload);
        }
    }

    private void testCommand(String name, List<Object> a, int line) {
        if (name.equals("etat") || name.equals("basculer")) {
            for (Object o : flatten(a.isEmpty() ? null : a.get(0))) {
                if (!(o instanceof Furni f)) throw new ScriptError(line, name + " : furni attendu, pas " + typeName(o));
                int v = name.equals("etat") ? (int) num(a.get(1), line) : testStates.getOrDefault(f.id(), 0) + 1;
                testStates.put(f.id(), v);
            }
            return;
        }
        if (!Set.of("annoncer", "dire", "log", "hud", "parler").contains(name)) return; // marcher, etiquette… : rien à montrer
        String msg = name + " " + join(a);
        testOut.add(msg);
        if (testEcho && !name.equals("hud")) System.out.println("  [" + msg + "]");
    }

    private static List<Object> flatten(Object o) {
        if (o instanceof List<?> l) return snapshot(l);
        List<Object> one = new ArrayList<>();
        one.add(o);
        return one;
    }

    /** « catégorie:id » de l'objet affiché au-dessus duquel on met une barre. */
    private String barKey(Object o, int line) {
        if (o instanceof Furni f) {
            UserItem it = room == null ? null : room.getUserItem(f.id());
            return (it != null && it.getBaseItem().getType() == polaris.hotel.items.FurnitureType.WALL ? "20:" : "10:") + f.id();
        }
        if (o instanceof Sprite sp) return sprites.containsKey(sp.id()) ? "-1:" + sp.id() : null;
        if (o instanceof Player || o instanceof Npc) {
            RoomUnit unit = unitOf(o);
            return unit == null ? null : "100:" + unit.getId();
        }
        if (o == null) return null;
        throw new ScriptError(line, "barre : il faut un furni, un joueur ou un bot, pas " + typeName(o));
    }

    /** Les barres et le bandeau ont changé : on les renvoie aux joueurs (regroupé, 15 fois par seconde au plus). */
    void overlayChanged() {
        if (room == null) return;
        if (overlayDirty.compareAndSet(false, true)) {
            plugin.scheduler().schedule(() -> {
                overlayDirty.set(false);
                plugin.broadcastOverlay(this);
            }, 66, TimeUnit.MILLISECONDS);
        }
    }

    // --- furnis temporaires ----------------------------------------------------------------------
    Furni placeFurni(String name, Tile t, int rot, int line) {
        if (room == null) { // mode test : un furni fictif, à sa place
            int fid = NEXT_BOT_ID.incrementAndGet();
            if (t != null) testFurni.put(fid, new Object[] {t.x(), t.y(), 0.0, rot, name});
            return new Furni(fid);
        }
        if (placed.size() >= MAX_PLACED) throw new ScriptError(line, "trop de furnis posés (" + MAX_PLACED + " max)");
        if (t == null) return null;
        polaris.hotel.items.Item base = polaris.Emulator.getGameEnvironment().getItemManager().getItem(name);
        if (base == null) throw new ScriptError(line, "poser : furni inconnu « " + name + " »");
        if (owner != null) {
            int same = 0;
            for (UserItem p : placed.values()) if (p.getBaseItem() == base) same++;
            String why = plugin.policy().checkFurni(owner, base, same);
            if (why != null) throw new ScriptError(line, "poser : " + why);
        }
        RoomTile tile = room.getLayout().getTile((short) t.x(), (short) t.y());
        if (tile == null) throw new ScriptError(line, "poser : la case (" + t.x() + ", " + t.y() + ") n'est pas dans la room");
        int id = room.getWiredRuntime().nextTemporaryItemId();
        if (id < 0) return null;
        UserItem item = polaris.Emulator.getGameEnvironment().getItemManager().createTemporaryItem(id, base, "0");
        if (item == null) return null;
        item.markTemporary(room.getOwnerId());
        Object err = room.placeFloorFurniAt(item, tile, rot, null);
        if (err != null && !err.toString().equals("NONE")) {
            plugin.log(roomId, "warn", "ligne " + line + " : impossible de poser " + name + " (" + err + ")");
            return null;
        }
        placed.put(item.getId(), item);
        if (!running) {   // le script s'est arrêté pendant la pose : on le retire tout de suite
            placed.remove(item.getId());
            removePlaced(List.of(item));
            throw new StopSignal();
        }
        return new Furni(item.getId());
    }

    /** Met un état sur une liste de furnis (mode test compris). */
    void setStates(List<Object> furnis, int state) {
        for (Object o : furnis) {
            if (!(o instanceof Furni f)) continue;
            if (room == null) {
                testStates.put(f.id(), state);
                continue;
            }
            UserItem it = room.getUserItem(f.id());
            if (it != null) setState(it, state);
        }
    }

    private void removePlaced(List<UserItem> items) {
        if (room == null || items.isEmpty()) return;
        for (UserItem it : items) {
            if (bars.remove("b:10:" + it.getId()) != null | bars.remove("l:10:" + it.getId()) != null) overlayChanged();
        }
        try {
            room.getItemManager().removeTemporaryItems(new ArrayList<>(items));
        } catch (RuntimeException e) {
            plugin.log(roomId, "warn", "retrait de furnis : " + e);
        }
    }

    // --- bots ---------------------------------------------------------------------------------
    Npc spawnBot(String name, String figure, Tile t, int line) {
        if (room == null) return new Npc(NEXT_BOT_ID.incrementAndGet()); // mode test
        if (bots.size() >= MAX_BOTS) throw new ScriptError(line, "trop de bots (" + MAX_BOTS + " max)");
        if (t == null) throw new ScriptError(line, "creer_bot : sur quelle case ?");
        RoomTile tile = room.getLayout().getTile((short) t.x(), (short) t.y());
        if (tile == null) throw new ScriptError(line, "creer_bot : la case (" + t.x() + ", " + t.y() + ") n'est pas dans la room");
        String botName = Policy.cleanName(name.isEmpty() ? "Bot" : name);
        if (botName.length() > 25) botName = botName.substring(0, 25);
        if (owner != null) {
            String why = plugin.policy().checkBot(owner, botName, bots.size());
            if (why != null) throw new ScriptError(line, "creer_bot : " + why);
        }
        int id = NEXT_BOT_ID.incrementAndGet();
        Bot bot = new Bot(id, botName, "", figure, UserGender.M, room.getOwnerId(), room.getOwnerName());
        bot.setCanWalk(false); // pas de promenade au hasard : il va là où le script l'envoie
        RoomUnit unit = new RoomUnit();
        unit.setRotation(RoomUserRotation.SOUTH);
        unit.setLocation(tile);
        double z = room.getTopHeightAt(tile.x, tile.y);
        unit.setPreviousLocationZ(z);
        unit.setZ(z);
        unit.setPathFinderRoom(room);
        unit.setRoomUnitType(RoomUnitType.BOT);
        unit.setCanWalk(true);
        bot.setRoomUnit(unit);
        bot.setRoom(room);
        room.addBot(bot);
        bots.put(id, bot);
        room.sendComposer(new RoomUsersComposer(bot).compose());
        room.sendComposer(new RoomUserStatusComposer(unit).compose());
        if (!running) {   // le script s'est arrêté pendant la création : on le retire tout de suite
            bots.remove(id);
            removeBot(bot);
            throw new StopSignal();
        }
        return new Npc(id);
    }

    /** ce bot a été créé par ce script (il ne doit jamais finir dans un inventaire) */
    boolean ownsBot(Bot b) {
        return b != null && bots.get(b.getId()) == b;
    }

    private void removeBot(Bot b) {
        RoomUnit unit = b.getRoomUnit();
        if (unit != null) {
            boolean had = bars.remove("b:100:" + unit.getId()) != null;
            had |= bars.remove("l:100:" + unit.getId()) != null;
            if (had) overlayChanged();
        }
        try {
            room.removeBot(b);
        } catch (RuntimeException ignored) {
        }
    }

    List<Object> botList() {
        List<Object> out = newList();
        if (room == null) return out;
        List<Integer> ids = new ArrayList<>(bots.keySet());
        Collections.sort(ids);
        for (int id : ids) out.add(new Npc(id));
        return out;
    }

    // --- actions sur la room ------------------------------------------------------------------
    private long uiWindow;
    private int uiCount;
    static final int MAX_UI_PER_SEC = 120;

    /** Les panneaux et effets ont leur propre limite (plus large que celle des messages du chat). */
    private synchronized boolean allowUi() {
        long now = System.currentTimeMillis();
        if (now - uiWindow > 1000) {
            uiWindow = now;
            uiCount = 0;
        }
        if (++uiCount <= MAX_UI_PER_SEC) return true;
        if (uiCount == MAX_UI_PER_SEC + 1) plugin.log(roomId, "warn", "plus de " + MAX_UI_PER_SEC + " panneaux ou effets en une seconde : les suivants sont ignorés");
        return false;
    }

    private synchronized boolean allowMsg() {
        long now = System.currentTimeMillis();
        if (now - rateWindow > 1000) {
            rateWindow = now;
            rateCount = 0;
        }
        return ++rateCount <= MAX_MSGS_PER_SEC;
    }

    private static String clip(String s) {
        return s.length() > 400 ? s.substring(0, 400) : s;
    }

    void whisper(User u, String msg) {
        if (u == null || u.getClient() == null || u.getRoomUnit() == null || msg.isEmpty() || !allowMsg()) return;
        RoomChatMessage m = new RoomChatMessage(clip(msg), u.getRoomUnit(), RoomChatMessageBubbles.WIRED);
        u.getClient().sendResponse(new RoomUserWhisperComposer(m));
    }

    void announce(String msg) {
        if (msg.isEmpty() || !allowMsg()) return;
        for (User u : room.getCurrentUsers().values()) {
            if (u == null || u.getClient() == null || u.getRoomUnit() == null) continue;
            RoomChatMessage m = new RoomChatMessage(clip(msg), u.getRoomUnit(), RoomChatMessageBubbles.WIRED);
            u.getClient().sendResponse(new RoomUserWhisperComposer(m));
        }
    }

    private void setState(UserItem it, int s) {
        String inter = it.getBaseItem().getInteractionType() == null ? "default"
                : it.getBaseItem().getInteractionType().getName().toLowerCase(Locale.ROOT);
        // l'état d'un trophée (sa gravure), d'un cadeau (son contenu), d'un post-it… est une donnée : on n'y touche pas
        if (!Policy.SAFE_INTERACTIONS.contains(inter) && !placed.containsKey(it.getId())) return;
        it.setExtradata(String.valueOf(s));
        it.needsUpdate(true);
        room.updateItemState(it);
        try {
            RoomTile origin = room.getLayout().getTile(it.getX(), it.getY());
            if (origin != null) {
                room.updateTiles(room.getLayout().getTilesAt(origin, it.getBaseItem().getWidth(),
                        it.getBaseItem().getLength(), it.getRotation()));
            }
        } catch (RuntimeException ignored) {
        }
    }

    /** Une case où aller : un furni, une case, une case au hasard d'une zone ou d'une liste. */
    Tile tileOf(Object target, int line) {
        if (room == null) { // mode test
            if (target instanceof Tile t) return t;
            if (target instanceof Zone z) return new Tile(z.x1(), z.y1());
            if (target instanceof Furni f && testFurni.get(f.id()) != null)
                return new Tile((int) testFurni.get(f.id())[0], (int) testFurni.get(f.id())[1]);
            if (target instanceof List<?> l && !l.isEmpty()) return tileOf(snapshot(l).get(0), line);
            return new Tile(0, 0);
        }
        switch (target) {
            case Tile t -> {
                return t;
            }
            case Furni f -> {
                UserItem it = room.getUserItem(f.id());
                return it == null ? null : new Tile(it.getX(), it.getY());
            }
            case Player p -> {
                User u = room.getUser(p.id());
                return u == null || u.getRoomUnit() == null ? null : new Tile(u.getRoomUnit().getX(), u.getRoomUnit().getY());
            }
            case Npc n -> {
                RoomUnit unit = unitOf(n);
                return unit == null ? null : new Tile(unit.getX(), unit.getY());
            }
            case Zone z -> {
                List<Tile> ok = new ArrayList<>();
                for (int x = Math.min(z.x1(), z.x2()); x <= Math.max(z.x1(), z.x2()); x++)
                    for (int y = Math.min(z.y1(), z.y2()); y <= Math.max(z.y1(), z.y2()); y++)
                        if (room.getLayout().getTile((short) x, (short) y) != null) ok.add(new Tile(x, y));
                return ok.isEmpty() ? null : ok.get(ThreadLocalRandom.current().nextInt(ok.size()));
            }
            case String s -> {
                List<UserItem> its = items(s, line);
                if (its.isEmpty()) return null;
                UserItem it = its.get(ThreadLocalRandom.current().nextInt(its.size()));
                return new Tile(it.getX(), it.getY());
            }
            case List<?> l -> {
                List<Object> snap = snapshot(l);
                if (snap.isEmpty()) return null;
                return tileOf(snap.get(ThreadLocalRandom.current().nextInt(snap.size())), line);
            }
            case null -> {
                return null;
            }
            default -> throw new ScriptError(line, "on ne peut pas aller vers " + typeName(target));
        }
    }

    /** Les furnis désignés : un furni, une liste, un type (« lt_lava »), une case ou une zone. */
    List<UserItem> items(Object target, int line) {
        List<UserItem> out = new ArrayList<>();
        if (room == null) return out; // mode test
        switch (target) {
            case Furni f -> {
                UserItem it = room.getUserItem(f.id());
                if (it != null) out.add(it);
            }
            case List<?> l -> {
                for (Object o : snapshot(l)) out.addAll(items(o, line));
            }
            case String s -> {
                String want = Lexer.fold(s);
                for (UserItem it : room.getFloorItems())
                    if (Lexer.fold(it.getBaseItem().getName()).equals(want)) out.add(it);
                for (UserItem it : room.getWallItems())
                    if (Lexer.fold(it.getBaseItem().getName()).equals(want)) out.add(it);
            }
            case Tile t -> out.addAll(room.getItemsAt(t.x(), t.y()));
            case Zone z -> {
                for (UserItem it : room.getFloorItems()) if (z.contains(it.getX(), it.getY())) out.add(it);
            }
            case null -> {}
            default -> throw new ScriptError(line, "ce n'est pas un furni : " + typeName(target));
        }
        return out;
    }

    List<Object> players() {
        List<Object> out = newList();
        if (room == null) {
            if (testPlayer != null) out.add(testPlayer);
            return out;
        }
        for (User u : room.getCurrentUsers().values()) out.add(player(u));
        return out;
    }

    static Player player(User u) {
        return new Player(u.getUserInfo().getId(), u.getUserInfo().getUsername());
    }

    // --- valeurs ------------------------------------------------------------------------------
    static List<Object> newList() {
        return Collections.synchronizedList(new ArrayList<>());
    }

    static List<Object> snapshot(List<?> l) {
        synchronized (l) {
            return new ArrayList<>(l);
        }
    }

    static boolean truthy(Object v) {
        if (v == null) return false;
        if (v instanceof Boolean b) return b;
        if (v instanceof Double d) return d != 0;
        if (v instanceof String s) return !s.isEmpty();
        if (v instanceof List<?> l) return !l.isEmpty();
        if (v instanceof Dict d) return d.size() > 0;
        return true;
    }

    static double num(Object v, int line) {
        if (v == null) return 0;
        if (v instanceof Double d) return d;
        if (v instanceof Boolean b) return b ? 1 : 0;
        if (v instanceof String s) {
            try {
                return Double.parseDouble(s.trim().replace(',', '.'));
            } catch (NumberFormatException e) {
                throw new ScriptError(line, "« " + s + " » n'est pas un nombre");
            }
        }
        throw new ScriptError(line, "un nombre est attendu, pas " + typeName(v));
    }

    static int index(List<?> l, Object idx, int line) {
        int i = (int) num(idx, line);
        if (i < 0) i = l.size() + 1 + i;
        if (i < 1 || i > l.size()) throw new ScriptError(line, "position " + i + " hors de la liste (1 à " + l.size() + ")");
        return i - 1;
    }

    static boolean eq(Object a, Object b) {
        if (a == null || b == null) return a == b;
        if (a instanceof Double x && b instanceof Double y) return x.doubleValue() == y.doubleValue();
        if (a instanceof Player x && b instanceof Player y) return x.id() == y.id();
        if (a instanceof String x && b instanceof String y) return x.equalsIgnoreCase(y);
        if ((a instanceof Double && b instanceof String) || (a instanceof String && b instanceof Double))
            return text(a).equalsIgnoreCase(text(b).trim());
        if (a instanceof Player x && b instanceof String y) return x.name().equalsIgnoreCase(y);
        if (a instanceof String x && b instanceof Player y) return y.name().equalsIgnoreCase(x);
        return a.equals(b);
    }

    static String fmt(double d) {
        if (d == Math.rint(d) && Math.abs(d) < 1e15) return Long.toString((long) d);
        String s = String.format(Locale.ROOT, "%.2f", d);
        while (s.endsWith("0")) s = s.substring(0, s.length() - 1);
        return s;
    }

    private static final ThreadLocal<int[]> TEXT_DEPTH = ThreadLocal.withInitial(() -> new int[1]);

    /** Le texte d'une valeur, pour les messages (rien → texte vide). */
    static String text(Object v) {
        return switch (v) {
            case null -> "";
            case Double d -> fmt(d);
            case Boolean b -> b ? "vrai" : "faux";
            case Player p -> p.name();
            case Npc n -> "bot " + n.id();
            case Furni f -> "furni " + f.id();
            case Tile t -> "(" + t.x() + ", " + t.y() + ")";
            case Zone z -> "zone(" + z.x1() + ", " + z.y1() + ", " + z.x2() + ", " + z.y2() + ")";
            case Sprite sp -> "sprite " + sp.id();
            case Dict d -> {
                StringBuilder sb = new StringBuilder("{");
                for (Object[] e : d.entries()) {
                    if (sb.length() > 1) sb.append(", ");
                    if (sb.length() > 2000) {
                        sb.append("…");
                        break;
                    }
                    sb.append(e[0]).append(": ").append(e[1] instanceof String s ? "\"" + s + "\"" : (e[1] == null ? "rien" : text(e[1])));
                }
                yield sb.append("}").toString();
            }
            case List<?> l -> {
                // borné en taille et en profondeur : une liste qui se contient elle-même ne fait pas planter
                if (TEXT_DEPTH.get()[0] > 8) yield "[…]";
                TEXT_DEPTH.get()[0]++;
                try {
                    StringBuilder sb = new StringBuilder("[");
                    for (Object o : snapshot(l)) {
                        if (sb.length() > 1) sb.append(", ");
                        if (sb.length() > 4000) {
                            sb.append("…");
                            break;
                        }
                        sb.append(o instanceof String s ? "\"" + s + "\"" : (o == null ? "rien" : text(o)));
                    }
                    yield sb.append("]").toString();
                } finally {
                    TEXT_DEPTH.get()[0]--;
                }
            }
            default -> String.valueOf(v);
        };
    }

    static String join(List<Object> a) {
        StringBuilder sb = new StringBuilder();
        for (Object o : a) {
            if (sb.length() > 0) sb.append(' ');
            sb.append(o == null ? "rien" : text(o));
        }
        return sb.toString();
    }

    static String typeName(Object v) {
        return switch (v) {
            case null -> "rien";
            case Double d -> "un nombre";
            case String s -> "un texte";
            case Boolean b -> "un booléen";
            case Player p -> "un joueur";
            case Npc n -> "un bot";
            case Furni f -> "un furni";
            case Tile t -> "une case";
            case Zone z -> "une zone";
            case List<?> l -> "une liste";
            case Dict d -> "un dictionnaire";
            case Sprite sp -> "un sprite";
            case Values.Ui u -> "un élément de panneau";
            default -> "une valeur";
        };
    }

    RoomScriptPlugin plugin() {
        return plugin;
    }
}
