package roomscript;
import java.nio.file.*;
public class ParseTest {
    public static void main(String[] a) throws Exception {
        try (var ds = Files.newDirectoryStream(Path.of(a[0]))) {
            for (Path p : ds) {
                String src = Files.readString(p);
                try {
                    Ast.Program prog = Parser.parse(src);
                    System.out.println("OK   " + p.getFileName() + "  handlers=" + prog.handlers().size() + " funcs=" + prog.funcs().size() + " init=" + prog.init().size());
                } catch (ScriptError e) {
                    System.out.println("ERR  " + p.getFileName() + "  " + e);
                }
            }
        }
    }
}
