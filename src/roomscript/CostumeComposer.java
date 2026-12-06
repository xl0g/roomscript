package roomscript;

import io.netty.buffer.ByteBuf;
import polaris.hotel.users.User;
import polaris.messages.ServerMessage;
import polaris.messages.outgoing.MessageComposer;
import polaris.messages.outgoing.rooms.users.RoomUserDataComposer;

/**
 * L'apparence d'un joueur dans la room, avec un autre look (un costume) : le paquet normal de l'émulateur, dont on ne
 * change que le look. Rien n'est écrit sur le compte : c'est seulement ce que voient les joueurs de la room.
 * (On recopie le reste du paquet tel quel pour rester compatible avec les versions de l'émulateur qui y ajoutent des
 * champs ; le début, l'id de l'avatar puis le look, est le même partout.)
 */
final class CostumeComposer extends MessageComposer {
    private final User user;
    private final String look;

    CostumeComposer(User user, String look) {
        this.user = user;
        this.look = look;
    }

    @Override
    protected ServerMessage composeInternal() {
        ByteBuf orig = new RoomUserDataComposer(user).compose().get();
        try {
            return rewrite(orig, look, this.response);
        } finally {
            orig.release();
        }
    }

    /** Recopie le paquet « orig » (avec sa longueur en tête) dans « out », en remplaçant le look (2e champ). */
    static ServerMessage rewrite(ByteBuf orig, String look, ServerMessage out) {
        orig.readInt();                       // longueur
        int header = orig.readShort();
        int unitId = orig.readInt();
        int len = orig.readUnsignedShort();   // le vrai look, remplacé
        orig.skipBytes(len);
        byte[] rest = new byte[orig.readableBytes()];
        orig.readBytes(rest);
        out.init(header);
        out.appendInt(unitId);
        out.appendString(look);
        out.appendRawBytes(rest);
        return out;
    }
}
