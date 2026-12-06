package roomscript;

import java.awt.Graphics2D;
import java.awt.RenderingHints;
import java.awt.image.BufferedImage;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.net.Inet4Address;
import java.net.Inet6Address;
import java.net.InetAddress;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.Statement;
import java.time.Duration;
import java.util.ArrayList;
import java.util.HexFormat;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.Consumer;
import java.util.regex.Pattern;
import javax.imageio.IIOImage;
import javax.imageio.ImageIO;
import javax.imageio.ImageReader;
import javax.imageio.ImageWriteParam;
import javax.imageio.ImageWriter;
import javax.imageio.stream.ImageInputStream;
import javax.imageio.stream.ImageOutputStream;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import polaris.Emulator;

/**
 * Les images et les sons des scripts. Le serveur les télécharge lui-même (les navigateurs des joueurs ne contactent jamais
 * le site d'origine), les vérifie, les garde en base et les envoie aux clients par le canal du plugin.
 * <ul>
 *   <li>bibliothèque : « img:nom » et « son:nom », ajoutés par un staff (permission acc_roomscript_media) ;</li>
 *   <li>adresses directes (https://…) dans un script : seulement si le propriétaire de la room a cette permission ;</li>
 *   <li>images : PNG, JPG ou GIF, décodées puis réencodées (au plus 512 px de côté) ; un GIF animé déjà petit est gardé tel
 *       quel après avoir été décodé sans erreur ;</li>
 *   <li>sons : MP3, OGG, WAV ou M4A reconnus à leurs premiers octets, 2 Mo au plus ;</li>
 *   <li>pas d'adresse du réseau interne (127.0.0.1, 10.x, 192.168.x, 169.254.x…), ni à l'aller ni après une redirection.</li>
 * </ul>
 */
final class Media {
    private static final Logger LOGGER = LoggerFactory.getLogger("RoomScript");
    static final Pattern NAME = Pattern.compile("[a-z0-9_]{1,32}");
    static final int MAX_DOWNLOAD_IMG = 8 * 1024 * 1024;
    static final int MAX_SOUND = 2 * 1024 * 1024;
    static final int MAX_SIDE = 512;
    static final int MAX_GIF_KEPT = 1024 * 1024;
    static final long MAX_PIXELS = 6_000_000L;   // ~24 Mo décodée : pas de « bombe » qui remplit la mémoire
    private static final long RETRY_FAILED_MS = 60_000;
    private static final long CACHE_BYTES = 48L * 1024 * 1024;

    record Meta(String key, String kind, String mime, String hash, int size, String url, String by) {}

    /** Ce qu'on garde d'un fichier vérifié. */
    record Blob(byte[] data, String mime) {}

    static final class MediaError extends Exception {
        MediaError(String msg) {
            super(msg, null, false, false);
        }
    }

    /** D'où viennent les connexions (l'émulateur ; un test peut en donner une autre). */
    interface Db {
        Connection get() throws java.sql.SQLException;
    }

    private final Db db;

    Media() {
        this(() -> Emulator.getDatabase().getDataSource().getConnection());
    }

    Media(Db db) {
        this.db = db;
    }

    private final ConcurrentHashMap<String, Meta> index = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<String, CompletableFuture<Meta>> inflight = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<String, long[]> failedAt = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<String, String> failedWhy = new ConcurrentHashMap<>();
    private final LinkedHashMap<String, byte[]> cache = new LinkedHashMap<>(16, 0.75f, true);
    private long cacheBytes;
    // 3 fils, et 200 demandes en attente au plus (au-delà, refusées tout de suite)
    private final ExecutorService pool = new java.util.concurrent.ThreadPoolExecutor(3, 3, 0, java.util.concurrent.TimeUnit.MILLISECONDS,
            new java.util.concurrent.ArrayBlockingQueue<>(200), r -> {
                Thread t = new Thread(r, "roomscript-media");
                t.setDaemon(true);
                return t;
            }, new java.util.concurrent.ThreadPoolExecutor.AbortPolicy());
    /** ferme un téléchargement trop lent (un site qui envoie goutte à goutte ne bloque pas un fil) */
    private static final java.util.concurrent.ScheduledExecutorService WATCHDOG = Executors.newSingleThreadScheduledExecutor(r -> {
        Thread t = new Thread(r, "roomscript-media-watchdog");
        t.setDaemon(true);
        return t;
    });
    private final HttpClient http = HttpClient.newBuilder()
            .followRedirects(HttpClient.Redirect.NEVER)
            .connectTimeout(Duration.ofSeconds(6))
            .build();

    /** une tâche du pool ; si la file est pleine, un échec tout de suite plutôt qu'une exception chez l'appelant */
    private <T> CompletableFuture<T> async(java.util.function.Supplier<T> task) {
        try {
            return CompletableFuture.supplyAsync(task, pool);
        } catch (java.util.concurrent.RejectedExecutionException e) {
            return CompletableFuture.failedFuture(new IllegalStateException("trop de demandes d'images ou de sons en attente, réessaie plus tard"));
        }
    }

    // --- base de données ----------------------------------------------------------------------
    void init() {
        if (System.getProperty("java.awt.headless") == null) System.setProperty("java.awt.headless", "true");
        try (Connection c = db.get(); Statement s = c.createStatement()) {
            s.execute("CREATE TABLE IF NOT EXISTS roomscript_media (mkey VARCHAR(80) NOT NULL PRIMARY KEY, kind CHAR(3) NOT NULL, "
                    + "mime VARCHAR(32) NOT NULL, hash CHAR(64) NOT NULL, size INT NOT NULL, source_url TEXT NOT NULL, "
                    + "data MEDIUMBLOB NOT NULL, added_by INT NOT NULL DEFAULT 0, added_name VARCHAR(64) NOT NULL DEFAULT '', "
                    + "updated_at INT NOT NULL DEFAULT 0) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4");
            try (ResultSet rs = s.executeQuery("SELECT mkey, kind, mime, hash, size, source_url, added_name FROM roomscript_media")) {
                while (rs.next()) {
                    Meta m = new Meta(rs.getString(1), rs.getString(2), rs.getString(3), rs.getString(4), rs.getInt(5),
                            rs.getString(6), rs.getString(7));
                    index.put(m.key(), m);
                }
            }
        } catch (Exception e) {
            LOGGER.error("RoomScript : table des médias", e);
        }
    }

    void shutdown() {
        pool.shutdownNow();
    }

    private void store(Meta m, byte[] data, int userId) throws Exception {
        try (Connection c = db.get();
                PreparedStatement ps = c.prepareStatement("INSERT INTO roomscript_media (mkey, kind, mime, hash, size, source_url, data, "
                        + "added_by, added_name, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, UNIX_TIMESTAMP()) ON DUPLICATE KEY UPDATE "
                        + "kind = VALUES(kind), mime = VALUES(mime), hash = VALUES(hash), size = VALUES(size), source_url = VALUES(source_url), "
                        + "data = VALUES(data), added_by = VALUES(added_by), added_name = VALUES(added_name), updated_at = VALUES(updated_at)")) {
            ps.setString(1, m.key());
            ps.setString(2, m.kind());
            ps.setString(3, m.mime());
            ps.setString(4, m.hash());
            ps.setInt(5, data.length);
            ps.setString(6, m.url());
            ps.setBytes(7, data);
            ps.setInt(8, userId);
            ps.setString(9, m.by());
            ps.executeUpdate();
        }
        synchronized (cache) {
            put(m.hash(), data);
        }
        index.put(m.key(), m);
    }

    boolean remove(String key) {
        Meta m = index.remove(key);
        if (m == null) return false;
        try (Connection c = db.get();
                PreparedStatement ps = c.prepareStatement("DELETE FROM roomscript_media WHERE mkey = ?")) {
            ps.setString(1, key);
            ps.executeUpdate();
        } catch (Exception e) {
            LOGGER.error("RoomScript : suppression du média {}", key, e);
        }
        return true;
    }

    // --- consultation -------------------------------------------------------------------------
    Meta meta(String key) {
        return key == null ? null : index.get(key);
    }

    /** Les images et sons de la bibliothèque (pas les adresses vues dans des scripts), triés. */
    List<Meta> library() {
        List<Meta> out = new ArrayList<>();
        for (Meta m : index.values()) if (m.key().startsWith("img:") || m.key().startsWith("son:")) out.add(m);
        out.sort((a, b) -> a.key().compareTo(b.key()));
        return out;
    }

    java.util.Set<String> libraryKeys() {
        java.util.Set<String> out = new java.util.HashSet<>();
        for (Meta m : library()) out.add(m.key());
        return out;
    }

    /** Le contenu d'un média (cache mémoire, sinon la base). */
    CompletableFuture<byte[]> data(Meta m) {
        synchronized (cache) {
            byte[] d = cache.get(m.hash());
            if (d != null) return CompletableFuture.completedFuture(d);
        }
        return async(() -> {
            try (Connection c = db.get();
                    PreparedStatement ps = c.prepareStatement("SELECT data FROM roomscript_media WHERE mkey = ?")) {
                ps.setString(1, m.key());
                try (ResultSet rs = ps.executeQuery()) {
                    if (!rs.next()) throw new IllegalStateException("média supprimé");
                    byte[] d = rs.getBytes(1);
                    synchronized (cache) {
                        put(m.hash(), d);
                    }
                    return d;
                }
            } catch (RuntimeException e) {
                throw e;
            } catch (Exception e) {
                throw new IllegalStateException(e.getMessage(), e);
            }
        });
    }

    private void put(String hash, byte[] d) {
        byte[] old = cache.put(hash, d);
        if (old != null) cacheBytes -= old.length;
        cacheBytes += d.length;
        Iterator<Map.Entry<String, byte[]>> it = cache.entrySet().iterator();
        while (cacheBytes > CACHE_BYTES && it.hasNext()) {
            Map.Entry<String, byte[]> e = it.next();
            if (e.getKey().equals(hash)) continue;
            cacheBytes -= e.getValue().length;
            it.remove();
        }
    }

    // --- ajout ----------------------------------------------------------------------------------
    /** Ajoute (ou remplace) « img:nom » / « son:nom » dans la bibliothèque. */
    CompletableFuture<Meta> addNamed(String kind, String name, String url, int userId, String userName) {
        String key = kind + ":" + name;
        return async(() -> {
            try {
                Blob b = download(kind, url);
                Meta m = new Meta(key, kind, b.mime(), sha256(b.data()), b.data().length, url, userName);
                store(m, b.data(), userId);
                return m;
            } catch (MediaError e) {
                throw new IllegalStateException(e.getMessage());
            } catch (Exception e) {
                LOGGER.warn("RoomScript : média {} ({})", key, url, e);
                throw new IllegalStateException("enregistrement impossible : " + e.getMessage());
            }
        });
    }

    /** Une adresse vue dans un script : téléchargée une fois, en arrière-plan ; onError reçoit le message d'erreur. */
    void prefetch(String key, String kind, String url, Consumer<String> onError) {
        if (index.containsKey(key)) return;
        ensure(key, kind, url).whenComplete((m, err) -> {
            if (err != null && onError != null) onError.accept(cause(err));
        });
    }

    /** Le média d'une clé, téléchargé si c'est une adresse encore inconnue. */
    CompletableFuture<Meta> ensure(String key, String kind, String url) {
        Meta m = index.get(key);
        if (m != null) return CompletableFuture.completedFuture(m);
        if (url == null) return CompletableFuture.failedFuture(new IllegalStateException("introuvable"));
        long[] when = failedAt.get(key);
        if (when != null && System.currentTimeMillis() - when[0] < RETRY_FAILED_MS)
            return CompletableFuture.failedFuture(new IllegalStateException(failedWhy.getOrDefault(key, "indisponible")));
        return inflight.computeIfAbsent(key, k -> {
            CompletableFuture<Meta> f = async(() -> {
                try {
                    Blob b = download(kind, url);
                    Meta nm = new Meta(key, kind, b.mime(), sha256(b.data()), b.data().length, url, "");
                    store(nm, b.data(), 0);
                    failedAt.remove(key);
                    failedWhy.remove(key);
                    return nm;
                } catch (MediaError e) {
                    failedAt.put(key, new long[] {System.currentTimeMillis()});
                    failedWhy.put(key, e.getMessage());
                    throw new IllegalStateException(e.getMessage());
                } catch (Exception e) {
                    failedAt.put(key, new long[] {System.currentTimeMillis()});
                    failedWhy.put(key, "erreur : " + e.getMessage());
                    throw new IllegalStateException("erreur : " + e.getMessage());
                }
            });
            f.whenComplete((x, e) -> inflight.remove(key));
            return f;
        });
    }

    /** L'adresse d'origine d'une clé d'adresse (pour la retélécharger si elle n'est pas en base). */
    private final ConcurrentHashMap<String, String> urls = new ConcurrentHashMap<>();

    void remember(String key, String url) {
        if (urls.size() < 10_000) urls.putIfAbsent(key, url);
    }

    String urlOf(String key) {
        return urls.get(key);
    }

    static String cause(Throwable t) {
        while (t.getCause() != null && (t instanceof java.util.concurrent.CompletionException
                || t instanceof java.util.concurrent.ExecutionException)) t = t.getCause();
        return t.getMessage() == null ? t.toString() : t.getMessage();
    }

    // --- vérifications ----------------------------------------------------------------------------
    static String urlKey(String kind, String url) {
        return "url" + kind + ":" + sha256(url.trim().getBytes(StandardCharsets.UTF_8)).substring(0, 40);
    }

    /** null si l'adresse est acceptable (forme seulement : l'hôte est vérifié au téléchargement). */
    static String checkUrl(String url) {
        if (url.length() > 600) return "adresse trop longue";
        URI u;
        try {
            u = new URI(url.trim());
        } catch (Exception e) {
            return "adresse invalide";
        }
        String scheme = u.getScheme() == null ? "" : u.getScheme().toLowerCase(Locale.ROOT);
        if (!scheme.equals("https") && !scheme.equals("http")) return "seules les adresses http(s):// sont acceptées";
        if (u.getHost() == null || u.getHost().isBlank()) return "adresse sans nom de site";
        if (u.getUserInfo() != null) return "adresse avec identifiants refusée";
        int port = u.getPort();
        if (port != -1 && port != 80 && port != 443) return "port " + port + " refusé (80 ou 443 seulement)";
        return null;
    }

    /** Refuse les adresses du réseau interne, de la machine elle-même, etc. */
    static void checkHost(String host) throws MediaError {
        InetAddress[] all;
        try {
            all = InetAddress.getAllByName(host);
        } catch (Exception e) {
            throw new MediaError("site introuvable (" + host + ")");
        }
        for (InetAddress a : all) {
            if (a.isLoopbackAddress() || a.isAnyLocalAddress() || a.isLinkLocalAddress() || a.isSiteLocalAddress()
                    || a.isMulticastAddress())
                throw new MediaError("adresse interne refusée (" + host + ")");
            byte[] b = a.getAddress();
            if (a instanceof Inet4Address) {
                int b0 = b[0] & 0xff, b1 = b[1] & 0xff;
                if (b0 == 0 || b0 == 100 && b1 >= 64 && b1 <= 127 || b0 == 192 && b1 == 0 || b0 == 198 && (b1 == 18 || b1 == 19)
                        || b0 >= 224)
                    throw new MediaError("adresse réservée refusée (" + host + ")");
            } else if (a instanceof Inet6Address) {
                if ((b[0] & 0xfe) == 0xfc) throw new MediaError("adresse interne refusée (" + host + ")");
                boolean mapped = true;
                for (int i = 0; i < 10; i++) if (b[i] != 0) mapped = false;
                if (mapped && (b[10] & 0xff) == 0xff && (b[11] & 0xff) == 0xff) {
                    try {
                        InetAddress v4 = InetAddress.getByAddress(new byte[] {b[12], b[13], b[14], b[15]});
                        checkHost(v4.getHostAddress());
                    } catch (java.net.UnknownHostException e) {
                        throw new MediaError("adresse invalide");
                    }
                }
            }
        }
    }

    /** Télécharge (redirections suivies à la main, 3 au plus, chacune revérifiée) puis vérifie le fichier. */
    Blob download(String kind, String url) throws Exception {
        String why = checkUrl(url);
        if (why != null) throw new MediaError(why);
        int max = kind.equals("img") ? MAX_DOWNLOAD_IMG : MAX_SOUND;
        URI uri = new URI(url.trim());
        for (int hop = 0; hop <= 3; hop++) {
            checkHost(uri.getHost());
            HttpRequest req = HttpRequest.newBuilder(uri).timeout(Duration.ofSeconds(12))
                    .header("User-Agent", "Mozilla/5.0 (compatible; RoomScript-media/1.0)")
                    .header("Accept", kind.equals("img") ? "image/*" : "audio/*,*/*;q=0.5").GET().build();
            HttpResponse<InputStream> res = http.send(req, HttpResponse.BodyHandlers.ofInputStream());
            int code = res.statusCode();
            if (code >= 300 && code < 400) {
                res.body().close();
                String loc = res.headers().firstValue("location").orElse(null);
                if (loc == null) throw new MediaError("redirection sans adresse");
                uri = uri.resolve(loc);
                String w = checkUrl(uri.toString());
                if (w != null) throw new MediaError("redirection refusée : " + w);
                continue;
            }
            if (code != 200) {
                res.body().close();
                throw new MediaError("le site répond " + code);
            }
            long declared = res.headers().firstValueAsLong("content-length").orElse(-1);
            if (declared > max) {
                res.body().close();
                throw new MediaError("fichier trop gros (" + (declared / 1024) + " ko, " + (max / 1024) + " ko au plus)");
            }
            byte[] body;
            try (InputStream in = res.body()) {
                java.util.concurrent.ScheduledFuture<?> kill = WATCHDOG.schedule(() -> {
                    try {
                        in.close();
                    } catch (Exception ignored) {
                    }
                }, 20, java.util.concurrent.TimeUnit.SECONDS);
                try {
                    body = readCapped(in, max);
                } catch (java.io.IOException e) {
                    throw new MediaError("le site est trop lent ou a coupé la connexion");
                } finally {
                    kill.cancel(false);
                }
            }
            return kind.equals("img") ? processImage(body) : processSound(body);
        }
        throw new MediaError("trop de redirections");
    }

    private static byte[] readCapped(InputStream in, int max) throws Exception {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] buf = new byte[16384];
        int n;
        while ((n = in.read(buf)) > 0) {
            if (out.size() + n > max) throw new MediaError("fichier trop gros (" + (max / 1024) + " ko au plus)");
            out.write(buf, 0, n);
        }
        return out.toByteArray();
    }

    /** Décode l'image (en lisant d'abord sa taille, pour refuser les « bombes »), puis la réencode, réduite au besoin. */
    static Blob processImage(byte[] body) throws Exception {
        String format;
        int w, h, frames = 1;
        try (ImageInputStream iis = ImageIO.createImageInputStream(new ByteArrayInputStream(body))) {
            if (iis == null) throw new MediaError("ce n'est pas une image");
            Iterator<ImageReader> readers = ImageIO.getImageReaders(iis);
            if (!readers.hasNext()) throw new MediaError("format d'image non pris en charge (PNG, JPG ou GIF)");
            ImageReader r = readers.next();
            try {
                r.setInput(iis, false, true);
                format = r.getFormatName().toLowerCase(Locale.ROOT);
                if (!format.equals("png") && !format.equals("jpeg") && !format.equals("gif"))
                    throw new MediaError("format " + format + " non pris en charge (PNG, JPG ou GIF)");
                w = r.getWidth(0);
                h = r.getHeight(0);
                if (w <= 0 || h <= 0 || (long) w * h > MAX_PIXELS || w > 4096 || h > 4096)
                    throw new MediaError("image trop grande (" + w + "×" + h + ")");
                if (format.equals("gif")) {
                    try {
                        frames = r.getNumImages(true);
                    } catch (Exception e) {
                        frames = 1;
                    }
                    if (frames > 300) throw new MediaError("GIF animé trop long (" + frames + " images)");
                }
            } finally {
                r.dispose();
            }
        }
        BufferedImage img;
        try {
            img = ImageIO.read(new ByteArrayInputStream(body));
        } catch (Exception e) {
            throw new MediaError("image illisible");
        }
        if (img == null) throw new MediaError("image illisible");
        // un GIF animé déjà petit garde son animation (il vient d'être décodé sans erreur)
        if (format.equals("gif") && frames > 1 && body.length <= MAX_GIF_KEPT && w <= MAX_SIDE && h <= MAX_SIDE)
            return new Blob(body, "image/gif");
        double k = Math.min(1.0, (double) MAX_SIDE / Math.max(w, h));
        int nw = Math.max(1, (int) Math.round(w * k)), nh = Math.max(1, (int) Math.round(h * k));
        boolean alpha = img.getColorModel().hasAlpha();
        BufferedImage out = new BufferedImage(nw, nh, alpha ? BufferedImage.TYPE_INT_ARGB : BufferedImage.TYPE_INT_RGB);
        Graphics2D g = out.createGraphics();
        g.setRenderingHint(RenderingHints.KEY_INTERPOLATION, RenderingHints.VALUE_INTERPOLATION_BICUBIC);
        g.setRenderingHint(RenderingHints.KEY_RENDERING, RenderingHints.VALUE_RENDER_QUALITY);
        if (!alpha) {
            g.setColor(java.awt.Color.WHITE);
            g.fillRect(0, 0, nw, nh);
        }
        g.drawImage(img, 0, 0, nw, nh, null);
        g.dispose();
        ByteArrayOutputStream bos = new ByteArrayOutputStream();
        if (alpha) {
            ImageIO.write(out, "png", bos);
            return new Blob(bos.toByteArray(), "image/png");
        }
        ImageWriter wr = ImageIO.getImageWritersByFormatName("jpeg").next();
        try (ImageOutputStream ios = ImageIO.createImageOutputStream(bos)) {
            wr.setOutput(ios);
            ImageWriteParam p = wr.getDefaultWriteParam();
            p.setCompressionMode(ImageWriteParam.MODE_EXPLICIT);
            p.setCompressionQuality(0.88f);
            wr.write(null, new IIOImage(out, null, null), p);
        } finally {
            wr.dispose();
        }
        return new Blob(bos.toByteArray(), "image/jpeg");
    }

    /** Reconnaît le format d'un son à ses premiers octets. */
    static Blob processSound(byte[] b) throws MediaError {
        if (b.length < 64) throw new MediaError("fichier son vide ou trop court");
        if (b.length > MAX_SOUND) throw new MediaError("son trop gros (" + (MAX_SOUND / 1024) + " ko au plus)");
        if (b[0] == 'O' && b[1] == 'g' && b[2] == 'g' && b[3] == 'S') return new Blob(b, "audio/ogg");
        if (b[0] == 'R' && b[1] == 'I' && b[2] == 'F' && b[3] == 'F' && b[8] == 'W' && b[9] == 'A' && b[10] == 'V' && b[11] == 'E')
            return new Blob(b, "audio/wav");
        if (b[4] == 'f' && b[5] == 't' && b[6] == 'y' && b[7] == 'p') return new Blob(b, "audio/mp4");
        if (b[0] == 'I' && b[1] == 'D' && b[2] == '3') return new Blob(b, "audio/mpeg");
        if ((b[0] & 0xff) == 0xff && (b[1] & 0xe0) == 0xe0) return new Blob(b, "audio/mpeg");
        throw new MediaError("format de son non reconnu (MP3, OGG, WAV ou M4A)");
    }

    static String sha256(byte[] d) {
        try {
            return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(d));
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
    }
}
