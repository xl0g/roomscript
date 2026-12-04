package roomscript;

import java.awt.image.BufferedImage;
import java.io.ByteArrayOutputStream;
import javax.imageio.ImageIO;

/** Vérifications de Media sans base de données : adresses refusées, images réencodées, sons reconnus. */
public class MediaTest {
    static int ok, ko;

    static void check(boolean c, String what) {
        if (c) ok++;
        else {
            ko++;
            System.out.println("ÉCHEC : " + what);
        }
    }

    static String err(ThrowingRunnable r) {
        try {
            r.run();
            return null;
        } catch (Exception e) {
            return e.getMessage();
        }
    }

    interface ThrowingRunnable {
        void run() throws Exception;
    }

    static byte[] png(int w, int h, boolean alpha) throws Exception {
        BufferedImage img = new BufferedImage(w, h, alpha ? BufferedImage.TYPE_INT_ARGB : BufferedImage.TYPE_INT_RGB);
        for (int y = 0; y < h; y += 7) for (int x = 0; x < w; x += 5) img.setRGB(x, y, 0xff336699);
        ByteArrayOutputStream b = new ByteArrayOutputStream();
        ImageIO.write(img, "png", b);
        return b.toByteArray();
    }

    public static void main(String[] args) throws Exception {
        // adresses
        check(Media.checkUrl("https://i.imgur.com/abc.png") == null, "https ok");
        check(Media.checkUrl("http://exemple.fr/a.png") == null, "http ok");
        check(Media.checkUrl("ftp://exemple.fr/a.png") != null, "ftp refusé");
        check(Media.checkUrl("javascript:alert(1)") != null, "javascript refusé");
        check(Media.checkUrl("https://exemple.fr:8080/a.png") != null, "port refusé");
        check(Media.checkUrl("https://user:pass@exemple.fr/a.png") != null, "identifiants refusés");
        for (String h : new String[] {"127.0.0.1", "localhost", "10.1.2.3", "192.168.1.1", "172.16.0.5", "169.254.169.254", "0.0.0.0",
                "100.64.0.1", "::1", "fd00::1", "::ffff:127.0.0.1", "224.0.0.1"}) {
            check(err(() -> Media.checkHost(h)) != null, "hôte interne refusé : " + h);
        }
        check(err(() -> Media.checkHost("8.8.8.8")) == null, "hôte public accepté");
        // images
        Media.Blob b = Media.processImage(png(2000, 1000, false));
        BufferedImage r = ImageIO.read(new java.io.ByteArrayInputStream(b.data()));
        check(b.mime().equals("image/jpeg") && r.getWidth() == 512 && r.getHeight() == 256, "grande image réduite en JPEG 512×256");
        b = Media.processImage(png(300, 450, true));
        r = ImageIO.read(new java.io.ByteArrayInputStream(b.data()));
        check(b.mime().equals("image/png") && r.getWidth() == 300, "PNG transparent gardé en PNG, taille inchangée");
        check(err(() -> Media.processImage("pas une image du tout".getBytes())) != null, "texte refusé");
        check(err(() -> Media.processImage("<svg xmlns='http://www.w3.org/2000/svg'><script>alert(1)</script></svg>".getBytes())) != null, "SVG refusé");
        // un PNG qui annonce 30000 × 30000 : refusé avant décodage
        byte[] p = png(10, 10, false);
        p[16] = 0; p[17] = 0; p[18] = (byte) 0x75; p[19] = (byte) 0x30;
        p[20] = 0; p[21] = 0; p[22] = (byte) 0x75; p[23] = (byte) 0x30;
        String e = err(() -> Media.processImage(p));
        check(e != null, "PNG géant refusé (" + e + ")");
        // sons
        byte[] mp3 = new byte[200];
        mp3[0] = 'I'; mp3[1] = 'D'; mp3[2] = '3';
        check(Media.processSound(mp3).mime().equals("audio/mpeg"), "MP3 reconnu");
        byte[] ogg = new byte[200];
        ogg[0] = 'O'; ogg[1] = 'g'; ogg[2] = 'g'; ogg[3] = 'S';
        check(Media.processSound(ogg).mime().equals("audio/ogg"), "OGG reconnu");
        byte[] html = "<html><body>pas un son</body></html>                                                                ".getBytes();
        check(err(() -> Media.processSound(html)) != null, "HTML refusé comme son");
        check(err(() -> Media.processSound(new byte[Media.MAX_SOUND + 1])) != null, "son trop gros refusé");
        // clés
        check(Media.urlKey("img", "https://a.b/c.png").matches("urlimg:[0-9a-f]{40}"), "clé d'adresse");
        // téléchargement réel (si le serveur a internet) : une image publique, puis une redirection vers l'intérieur
        if (args.length > 0) {
            Media m = new Media();
            for (String u : args) {
                try {
                    Media.Blob d = m.download(u.startsWith("son=") ? "son" : "img", u.replaceFirst("^son=", ""));
                    System.out.println("téléchargé " + u + " → " + d.mime() + " " + d.data().length + " octets");
                } catch (Exception ex) {
                    System.out.println("refusé " + u + " → " + ex.getMessage());
                }
            }
        }
        // base de données (si RS_DB_URL est fourni) : ajout, relecture après redémarrage, suppression
        String url = System.getenv("RS_DB_URL");
        if (url != null) {
            Media.Db db = () -> java.sql.DriverManager.getConnection(url, System.getenv("RS_DB_USER"), System.getenv("RS_DB_PASS"));
            Media m1 = new Media(db);
            m1.init();
            Media.Meta added = m1.addNamed("img", "test_rs", "https://www.google.com/images/branding/googlelogo/2x/googlelogo_color_272x92dp.png", 1, "test").get();
            check(added.key().equals("img:test_rs") && added.mime().equals("image/png"), "image ajoutée à la bibliothèque");
            Media m2 = new Media(db);
            m2.init();
            Media.Meta again = m2.meta("img:test_rs");
            check(again != null && again.hash().equals(added.hash()), "retrouvée après redémarrage");
            byte[] data = m2.data(again).get();
            check(data.length == added.size() && Media.sha256(data).equals(added.hash()), "contenu relu intact");
            check(m2.libraryKeys().contains("img:test_rs"), "listée");
            String bad = err(() -> m2.addNamed("img", "test_rs2", "http://127.0.0.1/x.png", 1, "test").get());
            check(bad != null && bad.contains("interne"), "adresse interne refusée à l'ajout (" + bad + ")");
            String key = Media.urlKey("img", "https://www.google.com/images/branding/googlelogo/2x/googlelogo_color_272x92dp.png");
            Media.Meta viaUrl = m2.ensure(key, "img", "https://www.google.com/images/branding/googlelogo/2x/googlelogo_color_272x92dp.png").get();
            check(viaUrl.hash().equals(added.hash()), "adresse directe téléchargée et gardée");
            check(m2.remove("img:test_rs") && m2.remove(key), "supprimées");
            Media m3 = new Media(db);
            m3.init();
            check(m3.meta("img:test_rs") == null, "plus là après suppression");
            m1.shutdown();
            m2.shutdown();
            m3.shutdown();
        }
        System.out.println("MediaTest : " + ok + " OK, " + ko + " échec(s)");
        if (ko > 0) System.exit(1);
    }
}
