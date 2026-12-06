package roomscript;

import io.netty.buffer.ByteBuf;
import polaris.messages.ServerMessage;

/** Le paquet d'apparence réécrit : même en-tête, même avatar, le nouveau look, et tout le reste intact. */
public class CostumeTest {
    public static void main(String[] args) {
        ServerMessage orig = new ServerMessage(3920);
        orig.appendInt(42);
        orig.appendString("hd-180-1.ch-210-66.lg-270-82");
        orig.appendString("M");
        orig.appendString("ma devise é");
        orig.appendInt(1234);
        orig.appendInt(7);
        orig.appendString("fin");
        ByteBuf in = orig.get();
        ServerMessage out = CostumeComposer.rewrite(in, "hd-180-1361.ch-215-1218.lg-275-110", new ServerMessage());
        in.release();
        ByteBuf b = out.get();
        int len = b.readInt();
        int header = b.readShort();
        int unit = b.readInt();
        String look = str(b);
        String gender = str(b);
        String motto = str(b);
        int score = b.readInt(), x = b.readInt();
        String last = str(b);
        boolean ok = len == b.capacity() - 4 || len == b.writerIndex() - 4;
        ok &= header == 3920 && unit == 42 && look.equals("hd-180-1361.ch-215-1218.lg-275-110") && gender.equals("M")
                && motto.equals("ma devise é") && score == 1234 && x == 7 && last.equals("fin") && b.readableBytes() == 0;
        System.out.println("CostumeTest : " + (ok ? "OK" : "ÉCHEC") + " (en-tête " + header + ", avatar " + unit + ", look " + look + ", reste : "
                + gender + " / " + motto + " / " + score + " / " + x + " / " + last + ")");
        System.out.println("look valide : " + Engine.validLook("hd-180-1.ch-215-110.lg-275-110.sh-290-110.hr-115-1045")
                + ", look piégé refusé : " + !Engine.validLook("hd-180-1\"<script>") + ", vide refusé : " + !Engine.validLook(""));
        if (!ok) System.exit(1);
    }

    static String str(ByteBuf b) {
        int n = b.readUnsignedShort();
        byte[] d = new byte[n];
        b.readBytes(d);
        return new String(d, java.nio.charset.StandardCharsets.UTF_8);
    }
}
